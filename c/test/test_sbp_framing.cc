/*
 * Copyright (C) 2026 Swift Navigation Inc.
 * Contact: Swift Navigation <dev@swift-nav.com>
 *
 * This source is subject to the license found in the file 'LICENSE' which must
 * be distributed together with this source. All other rights reserved.
 *
 * THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
 * EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
 * WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.
 */

/* Tests how sbp_process finds frames in a byte stream that has damaged
 * frames, stray bytes and cut-off frames in it. A frame is returned only if
 * its CRC is correct. After a candidate frame fails, the search for the next
 * preamble starts at the byte after the preamble of that candidate. */

#include <gtest/gtest.h>
#include <sbp.h>
#include <string.h>

#include <algorithm>
#include <vector>

namespace {

using Bytes = std::vector<u8>;

/* Frame i has sender ID kFirstSender + i. The sender IDs that the callback
 * records show which frames sbp_process returned. */
constexpr u16 kFirstSender = 0x1000;
constexpr u16 kNumFrames = 16;

/* An in-memory byte stream for the read and write functions. */
struct ByteStream {
  Bytes bytes;
  size_t pos = 0;
  /* The most bytes that one read call returns. */
  u32 max_read = SBP_MAX_FRAME_LEN;
  /* Set when read is asked for bytes and no bytes are left. */
  bool drained = false;
  /* The number of read calls with n == 0. */
  u32 n_zero_reads = 0;
};

s32 stream_write(u8* buff, u32 n, void* context) {
  auto* stream = static_cast<ByteStream*>(context);
  stream->bytes.insert(stream->bytes.end(), buff, buff + n);
  return static_cast<s32>(n);
}

s32 stream_read(u8* buff, u32 n, void* context) {
  auto* stream = static_cast<ByteStream*>(context);
  if (n == 0) {
    stream->n_zero_reads++;
    return 0;
  }
  const size_t count =
      std::min({static_cast<size_t>(n), static_cast<size_t>(stream->max_read),
                stream->bytes.size() - stream->pos});
  if (count == 0) {
    stream->drained = true;
    return 0;
  }
  memcpy(buff, &stream->bytes[stream->pos], count);
  stream->pos += count;
  return static_cast<s32>(count);
}

void record_sender(u16 sender_id, sbp_msg_type_t msg_type, const sbp_msg_t* msg,
                   void* context) {
  (void)msg_type;
  (void)msg;
  static_cast<std::vector<u16>*>(context)->push_back(sender_id);
}

/* Encodes test frame `index`. The payload lengths are different, one frame in
 * four has a zero-length payload, and some payloads contain 0x55 bytes. */
Bytes encode_frame(u16 index) {
  sbp_state_t s;
  sbp_state_init(&s);
  ByteStream out;
  sbp_state_set_io_context(&s, &out);

  sbp_msg_t msg;
  memset(&msg, 0, sizeof(msg));
  sbp_msg_type_t msg_type = SbpMsgSettingsSave;
  switch (index % 4) {
    case 0:
      msg_type = SbpMsgLog;
      msg.log.level = 6;
      sbp_msg_log_text_printf(&msg.log, false, nullptr, "frame %u",
                              static_cast<unsigned>(index));
      break;
    case 1:
      msg_type = SbpMsgUserData;
      msg.user_data.n_contents = static_cast<u8>(20 + (9 * index));
      for (u8 i = 0; i < msg.user_data.n_contents; i++) {
        msg.user_data.contents[i] = static_cast<u8>(i % 3 == 0 ? 0x55 : i);
      }
      break;
    case 3:
      msg_type = SbpMsgHeartbeat;
      msg.heartbeat.flags = 0x55555555;
      break;
    default:
      /* SbpMsgSettingsSave has a zero-length payload. */
      break;
  }
  EXPECT_EQ(
      sbp_message_send(&s, msg_type, static_cast<u16>(kFirstSender + index),
                       &msg, &stream_write),
      SBP_OK);
  return out.bytes;
}

/* The bytes of frames [begin, end). */
Bytes join(const std::vector<Bytes>& frames, size_t begin, size_t end) {
  Bytes out;
  for (size_t i = begin; i < end; i++) {
    out.insert(out.end(), frames[i].begin(), frames[i].end());
  }
  return out;
}

Bytes join(const std::vector<Bytes>& frames) {
  return join(frames, 0, frames.size());
}

/* All frames, with `extra` put in front of frame `before`. */
Bytes insert_before(const std::vector<Bytes>& frames, size_t before,
                    const Bytes& extra) {
  Bytes out = join(frames, 0, before);
  out.insert(out.end(), extra.begin(), extra.end());
  Bytes rest = join(frames, before, frames.size());
  out.insert(out.end(), rest.begin(), rest.end());
  return out;
}

/* The sender IDs of frames [begin, end), without frame `skip`. */
std::vector<u16> senders_of(u16 begin, u16 end, u16 skip = kNumFrames) {
  std::vector<u16> out;
  for (u16 i = begin; i < end; i++) {
    if (i != skip) {
      out.push_back(static_cast<u16>(kFirstSender + i));
    }
  }
  return out;
}

/* 50 bytes that do not contain the preamble. */
Bytes garbage() {
  Bytes out;
  for (u32 i = 0; i < 50; i++) {
    const u8 b = static_cast<u8>((i * 37) + 11);
    out.push_back(b == 0x55 ? 0x54 : b);
  }
  return out;
}

/* The test parameter is the most bytes that one read call returns. */
class SbpProcessFraming : public ::testing::TestWithParam<u32> {
 protected:
  void SetUp() override {
    for (u16 i = 0; i < kNumFrames; i++) {
      frames_.push_back(encode_frame(i));
    }
    sbp_state_init(&state_);
    in_.max_read = GetParam();
    sbp_state_set_io_context(&state_, &in_);
    sbp_all_message_callback_register(&state_, &record_sender, &senders_,
                                      &node_);
  }

  /* Appends `bytes` to the input. Then calls sbp_process until it asks read
   * for more bytes than the input has. sbp_process calls read only after it
   * has parsed all the bytes that it holds. */
  void feed(const Bytes& bytes) {
    in_.bytes.insert(in_.bytes.end(), bytes.begin(), bytes.end());
    in_.drained = false;
    /* The limit stops a parser that never asks for more input. */
    const size_t max_calls = (20 * in_.bytes.size()) + 100;
    for (size_t i = 0; i < max_calls && !in_.drained; i++) {
      const s8 ret = sbp_process(&state_, &stream_read);
      if (ret == SBP_CRC_ERROR) {
        n_crc_errors_++;
      } else {
        EXPECT_GE(ret, SBP_OK) << "sbp_process returned an error";
      }
    }
    EXPECT_TRUE(in_.drained) << "sbp_process did not read all the input";
  }

  std::vector<Bytes> frames_;
  sbp_state_t state_{};
  ByteStream in_;
  sbp_msg_callbacks_node_t node_{};
  std::vector<u16> senders_;
  int n_crc_errors_ = 0;
};

TEST_P(SbpProcessFraming, CleanStream) {
  feed(join(frames_));
  EXPECT_EQ(senders_, senders_of(0, kNumFrames));
  EXPECT_EQ(n_crc_errors_, 0);
}

TEST_P(SbpProcessFraming, ReadIsNotCalledForZeroLengthPayload) {
  feed(join(frames_));
  EXPECT_EQ(senders_, senders_of(0, kNumFrames));
  EXPECT_EQ(in_.n_zero_reads, 0u);
}

TEST_P(SbpProcessFraming, BadCrcDropsOnlyThatFrame) {
  frames_[5][SBP_FRAME_OFFSET_MSG] ^= 0xFF;
  feed(join(frames_));
  EXPECT_EQ(senders_, senders_of(0, kNumFrames, 5));
  EXPECT_GE(n_crc_errors_, 1);
}

TEST_P(SbpProcessFraming, LengthTooLongKeepsTheFramesItCovers) {
  frames_[4][SBP_FRAME_OFFSET_MSGLEN] = 0xFF;
  feed(join(frames_));
  EXPECT_EQ(senders_, senders_of(0, kNumFrames, 4));
  EXPECT_GE(n_crc_errors_, 1);
}

TEST_P(SbpProcessFraming, LengthTooShortDropsOnlyThatFrame) {
  frames_[4][SBP_FRAME_OFFSET_MSGLEN] = 1;
  feed(join(frames_));
  EXPECT_EQ(senders_, senders_of(0, kNumFrames, 4));
  EXPECT_GE(n_crc_errors_, 1);
}

TEST_P(SbpProcessFraming, StrayPreambleWithMaxLengthKeepsAllFrames) {
  feed(insert_before(frames_, 4, {0x55, 0x01, 0x02, 0x03, 0x04, 0xFF}));
  EXPECT_EQ(senders_, senders_of(0, kNumFrames));
  EXPECT_GE(n_crc_errors_, 1);
}

TEST_P(SbpProcessFraming, SingleStrayPreambleKeepsAllFrames) {
  feed(insert_before(frames_, 4, {0x55}));
  EXPECT_EQ(senders_, senders_of(0, kNumFrames));
  EXPECT_GE(n_crc_errors_, 1);
}

TEST_P(SbpProcessFraming, StrayZeroKeepsAllFrames) {
  feed(insert_before(frames_, 4, {0x00}));
  EXPECT_EQ(senders_, senders_of(0, kNumFrames));
}

TEST_P(SbpProcessFraming, GarbageRunKeepsAllFrames) {
  feed(insert_before(frames_, 4, garbage()));
  EXPECT_EQ(senders_, senders_of(0, kNumFrames));
}

TEST_P(SbpProcessFraming, EmptyInput) {
  feed({});
  EXPECT_TRUE(senders_.empty());
}

TEST_P(SbpProcessFraming, OnlyGarbage) {
  feed(garbage());
  EXPECT_TRUE(senders_.empty());
}

TEST_P(SbpProcessFraming, CutOffLastFrameIsNotReturned) {
  Bytes stream = join(frames_);
  stream.resize(stream.size() - 3);
  feed(stream);
  EXPECT_EQ(senders_, senders_of(0, kNumFrames - 1));
}

TEST_P(SbpProcessFraming, CutOffCandidateWaitsForMoreBytes) {
  /* The stray header declares a 255-byte payload, which is longer than the
   * last three frames together. */
  Bytes tail = join(frames_, kNumFrames - 3, kNumFrames);
  ASSERT_LT(tail.size(), SBP_MAX_PAYLOAD_LEN + SBP_CRC_LEN);
  Bytes stream = join(frames_, 0, kNumFrames - 3);
  const Bytes stray = {0x55, 0x01, 0x02, 0x03, 0x04, 0xFF};
  stream.insert(stream.end(), stray.begin(), stray.end());
  stream.insert(stream.end(), tail.begin(), tail.end());

  /* sbp_process has no end-of-input signal, so it holds the cut-off
   * candidate and the frames in it. */
  feed(stream);
  EXPECT_EQ(senders_, senders_of(0, kNumFrames - 3));

  /* More bytes complete the candidate, it fails the CRC check, and the
   * frames in it are returned. */
  feed(Bytes(SBP_MAX_FRAME_LEN, 0x00));
  EXPECT_EQ(senders_, senders_of(0, kNumFrames));
  EXPECT_GE(n_crc_errors_, 1);
}

INSTANTIATE_TEST_SUITE_P(
    ReadSizes, SbpProcessFraming,
    ::testing::Values(1u, 3u, static_cast<u32>(SBP_MAX_FRAME_LEN)));

}  // namespace
