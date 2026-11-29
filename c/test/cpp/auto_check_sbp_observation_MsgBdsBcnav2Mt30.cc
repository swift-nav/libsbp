/*
 * Copyright (C) 2015-2021 Swift Navigation Inc.
 * Contact: https://support.swiftnav.com
 *
 * This source is subject to the license found in the file 'LICENSE' which must
 * be distributed together with this source. All other rights reserved.
 *
 * THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
 * EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
 * WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.
 */

// This file was auto-generated from
// spec/tests/yaml/swiftnav/sbp/observation/test_MsgBdsBcnav2Mt30.yaml by
// generate.py. Do not modify by hand!

#include <gtest/gtest.h>
#include <libsbp/cpp/message_handler.h>
#include <libsbp/cpp/state.h>
#include <libsbp/sbp.h>
#include <algorithm>

namespace {

template <typename T, typename U>
void assign(T &dest, const U &source) {
  dest = static_cast<T>(source);
}
class Testauto_check_sbp_observation_MsgBdsBcnav2Mt300
    : public ::testing::Test {
 public:
  Testauto_check_sbp_observation_MsgBdsBcnav2Mt300() {
    assign(test_msg_.a0, -0.0005119999987073243);
    assign(test_msg_.a1, 1.000000082740371e-11);
    assign(test_msg_.a2, 0.0);
    assign(test_msg_.alpha1, 25.625);
    assign(test_msg_.alpha2, -2.375);
    assign(test_msg_.alpha3, 4.5);
    assign(test_msg_.alpha4, 3.125);
    assign(test_msg_.alpha5, -6.25);
    assign(test_msg_.alpha6, 1.25);
    assign(test_msg_.alpha7, -0.875);
    assign(test_msg_.alpha8, 0.5);
    assign(test_msg_.alpha9, -1.625);
    assign(test_msg_.gd_valid, 7);
    assign(test_msg_.health, 0);
    assign(test_msg_.integrity, 0);
    assign(test_msg_.iodc, 361);
    assign(test_msg_.isc_b2ad, -2.6193447411060333e-09);
    assign(test_msg_.sid.code, 47);
    assign(test_msg_.sid.sat, 30);
    assign(test_msg_.sismai, 2);
    assign(test_msg_.t_msg.tow, 223217);
    assign(test_msg_.t_msg.wn, 2446);
    assign(test_msg_.tgd_b1cp, 5.878973752260208e-09);
    assign(test_msg_.tgd_b2ap, -1.2281816452741623e-08);
    assign(test_msg_.toc.tow, 223214);
    assign(test_msg_.toc.wn, 2446);
  }

  class SlowReader final : public sbp::IReader {
   public:
    SlowReader(const uint8_t *buf, uint32_t len)
        : sbp::IReader(), buf_{buf}, len_{len} {}

    s32 read(uint8_t *buf, const uint32_t n) override {
      if (n == 0) {
        return 0;
      }
      if (remaining() == 0) {
        return -1;
      }
      skip_next_read = !skip_next_read;
      if (skip_next_read) {
        return 0;
      }
      uint32_t real_n = std::min(n, 1u);
      memcpy(buf, buf_ + offset_, real_n);
      offset_ += real_n;
      return static_cast<s32>(real_n);
    }

    uint32_t remaining() const noexcept { return len_ - offset_; }

    static s32 read_static(uint8_t *buf, uint32_t len, void *ctx) {
      return static_cast<SlowReader *>(ctx)->read(buf, len);
    }

   private:
    const uint8_t *buf_;
    uint32_t len_;
    uint32_t offset_{};
    bool skip_next_read{};
  };

  class Reader final : public sbp::IReader {
   public:
    Reader(const uint8_t *buf, uint32_t len)
        : sbp::IReader(), buf_{buf}, len_{len} {}

    s32 read(uint8_t *buf, const uint32_t n) override {
      if (n == 0) {
        return 0;
      }
      uint32_t real_n = std::min(n, remaining());
      if (real_n == 0) {
        return -1;
      }
      memcpy(buf, buf_ + offset_, real_n);
      offset_ += real_n;
      return static_cast<s32>(real_n);
    }

    uint32_t remaining() const noexcept { return len_ - offset_; }

    static s32 read_static(uint8_t *buf, uint32_t len, void *ctx) {
      return static_cast<Reader *>(ctx)->read(buf, len);
    }

   private:
    const uint8_t *buf_;
    uint32_t len_;
    uint32_t offset_{};
  };

  class SlowWriter final : public sbp::IWriter {
   public:
    explicit SlowWriter(uint32_t max_len = cMaxLen)
        : IWriter(), max_len_{max_len} {}
    static constexpr uint32_t cMaxLen = SBP_MAX_FRAME_LEN;

    s32 write(const uint8_t *buf, uint32_t n) override {
      if (n == 0) {
        return 0;
      }
      uint32_t real_n = std::min(n, 1u);
      if (real_n == 0) {
        return -1;
      }
      memcpy(buf_ + offset_, buf, real_n);
      offset_ += real_n;
      return static_cast<s32>(real_n);
    }

    uint32_t remaining() const noexcept { return max_len_ - offset_; }

    const uint8_t *data() const noexcept { return buf_; }

    uint32_t len() const noexcept { return offset_; }

    static s32 write_static(const uint8_t *buf, uint32_t len, void *ctx) {
      return static_cast<SlowWriter *>(ctx)->write(buf, len);
    }

    static s32 write_c(uint8_t *buf, uint32_t len, void *ctx) {
      return static_cast<SlowWriter *>(ctx)->write(buf, len);
    }

   private:
    uint8_t buf_[cMaxLen];
    uint32_t max_len_;
    uint32_t offset_{};
  };

  class Writer final : public sbp::IWriter {
   public:
    explicit Writer(uint32_t max_len = cMaxLen)
        : IWriter(), max_len_{max_len} {}
    static constexpr uint32_t cMaxLen = SBP_MAX_FRAME_LEN;

    s32 write(const uint8_t *buf, uint32_t n) override {
      if (n == 0) {
        return 0;
      }
      uint32_t real_n = std::min(n, remaining());
      if (real_n == 0) {
        return -1;
      }
      memcpy(buf_ + offset_, buf, real_n);
      offset_ += real_n;
      return static_cast<s32>(real_n);
    }

    uint32_t remaining() const noexcept { return max_len_ - offset_; }

    const uint8_t *data() const noexcept { return buf_; }

    uint32_t len() const noexcept { return offset_; }

    static s32 write_static(const uint8_t *buf, uint32_t len, void *ctx) {
      return static_cast<Writer *>(ctx)->write(buf, len);
    }

    static s32 write_c(uint8_t *buf, uint32_t len, void *ctx) {
      return static_cast<Writer *>(ctx)->write(buf, len);
    }

   private:
    uint8_t buf_[cMaxLen];
    uint32_t max_len_;
    uint32_t offset_{};
  };

  struct CppHandler final
      : public sbp::MessageHandler<sbp_msg_bds_bcnav2_mt30_t> {
    using sbp::MessageHandler<sbp_msg_bds_bcnav2_mt30_t>::MessageHandler;

    struct Output final {
      uint16_t sender_id;
      sbp_msg_bds_bcnav2_mt30_t msg;
    };

    std::vector<Output> outputs{};

   protected:
    void handle_sbp_msg(uint16_t sender_id,
                        const sbp_msg_bds_bcnav2_mt30_t &msg) override {
      outputs.emplace_back();
      outputs.back().sender_id = sender_id;
      memcpy(&outputs.back().msg, &msg, sizeof(msg));
    }
  };

  struct CHandler final {
    explicit CHandler(sbp_state_t *state) : state_{state} {
      sbp_callback_register(state, SbpMsgBdsBcnav2Mt30,
                            &CHandler::callback_static, this, &node_);
    }

    ~CHandler() { sbp_remove_callback(state_, &node_); }

    struct Output final {
      uint16_t sender_id;
      sbp_msg_bds_bcnav2_mt30_t msg;
    };

    std::vector<Output> outputs{};

   private:
    void callback(uint16_t sender_id, sbp_msg_type_t msg_type,
                  const sbp_msg_t *msg) {
      ASSERT_EQ(msg_type, SbpMsgBdsBcnav2Mt30);
      outputs.emplace_back();
      outputs.back().sender_id = sender_id;
      memcpy(&outputs.back().msg, &msg->bds_bcnav2_mt30,
             sizeof(msg->bds_bcnav2_mt30));
    }

    static void callback_static(uint16_t sender_id, sbp_msg_type_t msg_type,
                                const sbp_msg_t *msg, void *ctx) {
      static_cast<CHandler *>(ctx)->callback(sender_id, msg_type, msg);
    }

    sbp_msg_callbacks_node_t node_{};
    sbp_state_t *state_;
  };

  struct TestMsgInfo {
    sbp_msg_bds_bcnav2_mt30_t test_msg;
    sbp_msg_t test_msg_wrapped;
    sbp_msg_type_t msg_type;
    uint16_t sender_id;
    uint8_t preamble;
    uint16_t crc;
    const uint8_t *encoded_frame;
    uint32_t frame_len;
    const uint8_t *encoded_payload;
    uint8_t payload_len;

    Reader get_frame_reader() const noexcept {
      return Reader{encoded_frame, frame_len};
    }

    Reader get_frame_reader(uint32_t max) const noexcept {
      assert(max <= frame_len);
      return Reader{encoded_frame, max};
    }

    SlowReader get_slow_frame_reader() const noexcept {
      return SlowReader{encoded_frame, frame_len};
    }

    Writer get_frame_writer() const noexcept { return Writer{frame_len}; }

    Writer get_frame_writer(uint32_t max) const noexcept { return Writer{max}; }

    SlowWriter get_slow_frame_writer() const noexcept {
      return SlowWriter{frame_len};
    }
  };

  TestMsgInfo get_test_msg_info() const noexcept {
    TestMsgInfo info;
    memcpy(&info.test_msg, &test_msg_, sizeof(test_msg_));
    memcpy(&info.test_msg_wrapped.bds_bcnav2_mt30, &test_msg_,
           sizeof(test_msg_));
    info.msg_type = static_cast<sbp_msg_type_t>(SbpMsgBdsBcnav2Mt30);
    info.sender_id = 61568;
    info.preamble = 0x55;
    info.crc = 0xCA3D;
    info.encoded_frame = encoded_frame_;
    info.frame_len = sizeof(encoded_frame_);
    info.encoded_payload = encoded_payload_;
    info.payload_len = 80;

    return info;
  }

 protected:
  void comparison_tests(const sbp_msg_bds_bcnav2_mt30_t &lesser,
                        const sbp_msg_bds_bcnav2_mt30_t &greater) {
    sbp_msg_t wrapped_lesser =
        sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::to_sbp_msg(lesser);
    sbp_msg_t wrapped_greater =
        sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::to_sbp_msg(greater);

    EXPECT_EQ(sbp_msg_bds_bcnav2_mt30_cmp(&lesser, &lesser), 0);
    EXPECT_EQ(sbp_msg_bds_bcnav2_mt30_cmp(&greater, &greater), 0);
    EXPECT_LE(sbp_msg_bds_bcnav2_mt30_cmp(&lesser, &greater), 0);
    EXPECT_GT(sbp_msg_bds_bcnav2_mt30_cmp(&greater, &lesser), 0);

    EXPECT_EQ(
        sbp_message_cmp(SbpMsgBdsBcnav2Mt30, &wrapped_lesser, &wrapped_lesser),
        0);
    EXPECT_EQ(sbp_message_cmp(SbpMsgBdsBcnav2Mt30, &wrapped_greater,
                              &wrapped_greater),
              0);
    EXPECT_LE(
        sbp_message_cmp(SbpMsgBdsBcnav2Mt30, &wrapped_lesser, &wrapped_greater),
        0);
    EXPECT_GT(
        sbp_message_cmp(SbpMsgBdsBcnav2Mt30, &wrapped_greater, &wrapped_lesser),
        0);

    // lesser vs lesser
    EXPECT_TRUE(lesser == lesser);
    EXPECT_FALSE(lesser != lesser);
    EXPECT_FALSE(lesser < lesser);
    EXPECT_TRUE(lesser <= lesser);
    EXPECT_FALSE(lesser > lesser);
    EXPECT_TRUE(lesser >= lesser);

    // greater vs greater
    EXPECT_TRUE(greater == greater);
    EXPECT_FALSE(greater != greater);
    EXPECT_FALSE(greater < greater);
    EXPECT_TRUE(greater <= greater);
    EXPECT_FALSE(greater > greater);
    EXPECT_TRUE(greater >= greater);

    // lesser vs greater
    EXPECT_FALSE(lesser == greater);
    EXPECT_TRUE(lesser != greater);
    EXPECT_TRUE(lesser < greater);
    EXPECT_TRUE(lesser <= greater);
    EXPECT_FALSE(lesser > greater);
    EXPECT_FALSE(lesser >= greater);

    // greater vs lesser
    EXPECT_FALSE(greater == lesser);
    EXPECT_TRUE(greater != lesser);
    EXPECT_FALSE(greater < lesser);
    EXPECT_FALSE(greater <= lesser);
    EXPECT_TRUE(greater > lesser);
    EXPECT_TRUE(greater >= lesser);
  }

  template <typename T,
            std::enable_if_t<std::is_integral<T>::value, bool> = true>
  void make_lesser_greater(T &lesser, T &greater) {
    if (lesser > std::numeric_limits<T>::min()) {
      lesser--;
    } else {
      greater++;
    }
  }

  template <typename T,
            std::enable_if_t<std::is_floating_point<T>::value, bool> = true>
  void make_lesser_greater(T &lesser, T &greater) {
    (void)lesser;
    greater += static_cast<T>(1.0);
  }

  void make_lesser_greater(sbp_string_t &lesser, sbp_string_t &greater) {
    if (greater.data[0] == 'z') {
      lesser.data[0]--;
    } else {
      greater.data[0]++;
    }
  }

  template <size_t N>
  void make_lesser_greater(char (&lesser)[N], char (&greater)[N]) {
    if (lesser[0] == 'z') {
      lesser[0]--;
    } else {
      greater[0]++;
    }
  }

 private:
  sbp_msg_bds_bcnav2_mt30_t test_msg_{};
  uint8_t encoded_frame_[80 + 8] = {
      85,  154, 0,   128, 240, 80,  30,  47,  241, 103, 3,   0,   142, 9,   0,
      0,   2,   238, 103, 3,   0,   142, 9,   189, 55,  6,   186, 0,   236, 47,
      45,  0,   0,   0,   0,   105, 1,   0,   0,   83,  178, 0,   0,   52,  177,
      0,   0,   202, 49,  7,   0,   0,   205, 65,  0,   0,   24,  192, 0,   0,
      144, 64,  0,   0,   72,  64,  0,   0,   200, 192, 0,   0,   160, 63,  0,
      0,   96,  191, 0,   0,   0,   63,  0,   0,   208, 191, 61,  202,
  };
  uint8_t encoded_payload_[80] = {
      30, 47,  241, 103, 3,   0,  142, 9,   0,   0,   2,   238, 103, 3,
      0,  142, 9,   189, 55,  6,  186, 0,   236, 47,  45,  0,   0,   0,
      0,  105, 1,   0,   0,   83, 178, 0,   0,   52,  177, 0,   0,   202,
      49, 7,   0,   0,   205, 65, 0,   0,   24,  192, 0,   0,   144, 64,
      0,  0,   72,  64,  0,   0,  200, 192, 0,   0,   160, 63,  0,   0,
      96, 191, 0,   0,   0,   63, 0,   0,   208, 191,
  };
};

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, EncodedLen) {
  auto info = get_test_msg_info();
  EXPECT_EQ(sbp_msg_bds_bcnav2_mt30_encoded_len(&info.test_msg),
            info.payload_len);

  EXPECT_EQ(
      sbp_message_encoded_len(SbpMsgBdsBcnav2Mt30, &info.test_msg_wrapped),
      info.payload_len);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, EncodeToBuf) {
  auto info = get_test_msg_info();
  uint8_t buf[80];
  uint8_t n_written;

  EXPECT_EQ(sbp_msg_bds_bcnav2_mt30_encode(&buf[0], sizeof(buf), &n_written,
                                           &info.test_msg),
            SBP_OK);
  EXPECT_EQ(n_written, 80);
  EXPECT_EQ(memcmp(&buf[0], info.encoded_payload, 80), 0);

  memset(&buf[0], 0, sizeof(buf));
  EXPECT_EQ(sbp_message_encode(&buf[0], sizeof(buf), &n_written,
                               SbpMsgBdsBcnav2Mt30, &info.test_msg_wrapped),
            SBP_OK);
  EXPECT_EQ(n_written, 80);
  EXPECT_EQ(memcmp(&buf[0], info.encoded_payload, 80), 0);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       EncodeToBufWithoutNwritten) {
  auto info = get_test_msg_info();
  uint8_t buf[80];

  EXPECT_EQ(sbp_msg_bds_bcnav2_mt30_encode(&buf[0], sizeof(buf), nullptr,
                                           &info.test_msg),
            SBP_OK);
  EXPECT_EQ(memcmp(&buf[0], info.encoded_payload, 80), 0);
}
TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       EncodedToBufUnderflow) {
  auto info = get_test_msg_info();
  uint8_t buf[80];

  for (uint8_t i = 0; i < 80; i++) {
    EXPECT_EQ(
        sbp_msg_bds_bcnav2_mt30_encode(&buf[0], i, nullptr, &info.test_msg),
        SBP_ENCODE_ERROR);
  }
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, DecodeFromBuf) {
  auto info = get_test_msg_info();
  sbp_msg_bds_bcnav2_mt30_t msg{};
  uint8_t n_read;

  EXPECT_EQ(sbp_msg_bds_bcnav2_mt30_decode(&info.encoded_payload[0],
                                           info.payload_len, &n_read, &msg),
            SBP_OK);
  EXPECT_EQ(n_read, 80);
  EXPECT_EQ(msg, info.test_msg);

  sbp_msg_t wrapped_msg{};
  EXPECT_EQ(sbp_message_decode(&info.encoded_payload[0], info.payload_len,
                               &n_read, SbpMsgBdsBcnav2Mt30, &wrapped_msg),
            SBP_OK);
  EXPECT_EQ(n_read, 80);
  EXPECT_EQ(msg, info.test_msg);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       DecodeFromBufWithoutNread) {
  auto info = get_test_msg_info();
  sbp_msg_bds_bcnav2_mt30_t msg{};

  EXPECT_EQ(sbp_msg_bds_bcnav2_mt30_decode(&info.encoded_payload[0],
                                           info.payload_len, nullptr, &msg),
            SBP_OK);
  EXPECT_EQ(msg, info.test_msg);
}
TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       DecodeFromBufUnderflow) {
  auto info = get_test_msg_info();
  sbp_msg_bds_bcnav2_mt30_t msg{};

  for (uint8_t i = 0; i < info.payload_len; i++) {
    int expected_return = SBP_DECODE_ERROR;

    EXPECT_EQ(sbp_msg_bds_bcnav2_mt30_decode(&info.encoded_payload[0], i,
                                             nullptr, &msg),
              expected_return);
  }
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       ReceiveThroughSbpState) {
  auto info = get_test_msg_info();
  sbp_state_t state;
  sbp_state_init(&state);

  auto reader = info.get_frame_reader();
  sbp_state_set_io_context(&state, &reader);

  CHandler handler{&state};

  while (reader.remaining() > 0) {
    EXPECT_GE(sbp_process(&state, &Reader::read_static), SBP_OK);
  }

  EXPECT_EQ(handler.outputs.size(), 1);
  EXPECT_EQ(handler.outputs[0].sender_id, info.sender_id);
  EXPECT_EQ(handler.outputs[0].msg, info.test_msg);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       ReceiveThroughSbpStateUnderflow) {
  auto info = get_test_msg_info();

  for (uint32_t i = 0; i < info.frame_len; i++) {
    sbp_state_t state;
    sbp_state_init(&state);

    auto reader = info.get_frame_reader(i);
    sbp_state_set_io_context(&state, &reader);

    CHandler handler(&state);

    int most_recent_return = sbp_process(&state, &Reader::read_static);
    while (most_recent_return == SBP_OK || reader.remaining() > 0) {
      most_recent_return = sbp_process(&state, &Reader::read_static);
    }

    EXPECT_NE(most_recent_return, SBP_OK);
    EXPECT_EQ(reader.remaining(), 0);

    EXPECT_EQ(handler.outputs.size(), 0);
  }
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, SlowRead) {
  auto info = get_test_msg_info();
  sbp_state_t state;
  sbp_state_init(&state);

  auto reader = info.get_slow_frame_reader();
  sbp_state_set_io_context(&state, &reader);

  CHandler handler{&state};

  while (reader.remaining() > 0) {
    EXPECT_GE(sbp_process(&state, &SlowReader::read_static), SBP_OK);
  }

  EXPECT_EQ(handler.outputs.size(), 1);
  EXPECT_EQ(handler.outputs[0].sender_id, info.sender_id);
  EXPECT_EQ(handler.outputs[0].msg, info.test_msg);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, BadCRC) {
  auto info = get_test_msg_info();
  uint8_t buf[SBP_MAX_FRAME_LEN];
  memcpy(&buf[0], info.encoded_frame, info.frame_len);

  // Introduce a CRC error which should cause an error return and no callback
  buf[info.frame_len - 1]++;

  sbp_state_t state;
  sbp_state_init(&state);

  Reader reader{buf, info.frame_len};
  sbp_state_set_io_context(&state, &reader);

  CHandler handler{&state};

  while (reader.remaining() > 0) {
    int res = sbp_process(&state, &Reader::read_static);
    EXPECT_EQ(res, reader.remaining() == 0 ? SBP_CRC_ERROR : SBP_OK);
  }

  EXPECT_EQ(handler.outputs.size(), 0);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, SendThroughSbpState) {
  auto info = get_test_msg_info();
  sbp_state_t state;
  sbp_state_init(&state);

  auto writer = info.get_frame_writer();
  sbp_state_set_io_context(&state, &writer);

  EXPECT_EQ(sbp_msg_bds_bcnav2_mt30_send(&state, info.sender_id, &info.test_msg,
                                         &Writer::write_c),
            SBP_OK);
  EXPECT_EQ(writer.len(), info.frame_len);
  EXPECT_EQ(memcmp(writer.data(), &info.encoded_frame[0], writer.len()), 0);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       SendWrappedThroughSbpState) {
  auto info = get_test_msg_info();
  sbp_state_t state;
  sbp_state_init(&state);

  auto writer = info.get_frame_writer();
  sbp_state_set_io_context(&state, &writer);

  EXPECT_EQ(sbp_message_send(&state, SbpMsgBdsBcnav2Mt30, info.sender_id,
                             &info.test_msg_wrapped, &Writer::write_c),
            SBP_OK);
  EXPECT_EQ(writer.len(), info.frame_len);
  EXPECT_EQ(memcmp(writer.data(), info.encoded_frame, info.frame_len), 0);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       SendThroughSbpStateUnderflow) {
  auto info = get_test_msg_info();

  for (uint32_t i = 0; i < info.frame_len; i++) {
    sbp_state_t state;
    sbp_state_init(&state);

    auto writer = info.get_frame_writer(i);
    sbp_state_set_io_context(&state, &writer);

    EXPECT_NE(sbp_message_send(&state, SbpMsgBdsBcnav2Mt30, info.sender_id,
                               &info.test_msg_wrapped, &Writer::write_c),
              SBP_OK);
    EXPECT_EQ(writer.len(), i);
    EXPECT_EQ(memcmp(writer.data(), info.encoded_frame, i), 0);
  }
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, DISABLED_SlowWrite) {
  auto info = get_test_msg_info();
  sbp_state_t state;
  sbp_state_init(&state);

  auto writer = info.get_slow_frame_writer();
  sbp_state_set_io_context(&state, &writer);

  EXPECT_EQ(sbp_message_send(&state, SbpMsgBdsBcnav2Mt30, info.sender_id,
                             &info.test_msg_wrapped, &SlowWriter::write_c),
            SBP_OK);
  EXPECT_EQ(writer.len(), info.frame_len);
  EXPECT_EQ(memcmp(writer.data(), info.encoded_frame, info.frame_len), 0);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, Comparison) {
  auto info = get_test_msg_info();
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.a0, greater.a0);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.a1, greater.a1);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.a2, greater.a2);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.alpha1, greater.alpha1);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.alpha2, greater.alpha2);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.alpha3, greater.alpha3);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.alpha4, greater.alpha4);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.alpha5, greater.alpha5);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.alpha6, greater.alpha6);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.alpha7, greater.alpha7);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.alpha8, greater.alpha8);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.alpha9, greater.alpha9);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.gd_valid, greater.gd_valid);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.health, greater.health);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.integrity, greater.integrity);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.iodc, greater.iodc);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.isc_b2ad, greater.isc_b2ad);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.sid.code, greater.sid.code);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.sid.sat, greater.sid.sat);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.sismai, greater.sismai);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.t_msg.tow, greater.t_msg.tow);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.t_msg.wn, greater.t_msg.wn);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.tgd_b1cp, greater.tgd_b1cp);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.tgd_b2ap, greater.tgd_b2ap);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.toc.tow, greater.toc.tow);
    comparison_tests(lesser, greater);
  }
  {
    sbp_msg_bds_bcnav2_mt30_t lesser = info.test_msg;
    sbp_msg_bds_bcnav2_mt30_t greater = info.test_msg;
    make_lesser_greater(lesser.toc.wn, greater.toc.wn);
    comparison_tests(lesser, greater);
  }
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, CppTraitsProperties) {
  // EXPECT_EQ(sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::id,
  // SbpMsgBdsBcnav2Mt30);
  EXPECT_STREQ(sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::name,
               "MSG_BDS_BCNAV2_MT30");
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, CppTraitsFromSbpMsgT) {
  auto info = get_test_msg_info();

  const sbp_msg_t &const_sbp_msg_t = info.test_msg_wrapped;
  sbp_msg_t &non_const_sbp_msg_t = info.test_msg_wrapped;

  const sbp_msg_bds_bcnav2_mt30_t &const_unwrapped =
      sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::get(const_sbp_msg_t);
  sbp_msg_bds_bcnav2_mt30_t &non_const_unwrapped =
      sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::get(non_const_sbp_msg_t);

  EXPECT_EQ((const void *)&const_sbp_msg_t, (const void *)&const_unwrapped);
  EXPECT_EQ((void *)&non_const_sbp_msg_t, (void *)&non_const_unwrapped);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, CppTraitsToSbpMsgT) {
  auto info = get_test_msg_info();

  sbp_msg_t msg1 =
      sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::to_sbp_msg(info.test_msg);
  EXPECT_EQ(msg1.bds_bcnav2_mt30, info.test_msg);

  sbp_msg_t msg2;
  sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::to_sbp_msg(info.test_msg,
                                                            &msg2);
  EXPECT_EQ(msg2.bds_bcnav2_mt30, info.test_msg);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, CppTraitsEncodedLen) {
  auto info = get_test_msg_info();
  EXPECT_EQ(
      sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::encoded_len(info.test_msg),
      info.payload_len);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       CppTraitsSendThroughSbpState) {
  auto info = get_test_msg_info();
  sbp_state_t state;
  sbp_state_init(&state);

  auto writer = info.get_frame_writer();
  sbp_state_set_io_context(&state, &writer);

  EXPECT_EQ(sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::send(
                &state, info.sender_id, info.test_msg, &Writer::write_c),
            SBP_OK);
  EXPECT_EQ(writer.len(), info.frame_len);
  EXPECT_EQ(memcmp(writer.data(), &info.encoded_frame[0], writer.len()), 0);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, CppTraitsEncodeToBuf) {
  auto info = get_test_msg_info();
  uint8_t buf[80];
  uint8_t n_written;

  EXPECT_EQ(sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::encode(
                &buf[0], sizeof(buf), &n_written, info.test_msg),
            SBP_OK);
  EXPECT_EQ(n_written, 80);
  EXPECT_EQ(memcmp(&buf[0], info.encoded_payload, 80), 0);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       CppTraitsDecodeFromBuf) {
  auto info = get_test_msg_info();
  sbp_msg_bds_bcnav2_mt30_t msg{};
  uint8_t n_read;

  EXPECT_EQ(sbp::MessageTraits<sbp_msg_bds_bcnav2_mt30_t>::decode(
                &info.encoded_payload[0], info.payload_len, &n_read, &msg),
            SBP_OK);
  EXPECT_EQ(n_read, 80);
  EXPECT_EQ(msg, info.test_msg);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       ReceiveThroughMessageHandler) {
  auto info = get_test_msg_info();
  auto reader = info.get_frame_reader();

  sbp::State state{};
  state.set_reader(&reader);

  CppHandler handler{&state};

  while (reader.remaining() > 0) {
    EXPECT_GE(state.process(), SBP_OK);
  }

  EXPECT_EQ(handler.outputs.size(), 1);
  EXPECT_EQ(handler.outputs[0].sender_id, info.sender_id);
  EXPECT_EQ(handler.outputs[0].msg, info.test_msg);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       ProcessSbpMsgTThroughMessageHandler) {
  auto info = get_test_msg_info();
  sbp::State state{};
  CppHandler handler(&state);

  state.process_message(info.sender_id, SbpMsgBdsBcnav2Mt30,
                        &info.test_msg_wrapped);

  EXPECT_EQ(handler.outputs.size(), 1);
  EXPECT_EQ(handler.outputs[0].sender_id, info.sender_id);
  EXPECT_EQ(handler.outputs[0].msg, info.test_msg);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300, SendThroughCppState) {
  auto info = get_test_msg_info();
  auto writer = info.get_frame_writer();

  sbp::State state{};
  state.set_writer(&writer);

  EXPECT_EQ(state.send_message(info.sender_id, info.test_msg), SBP_OK);
  EXPECT_EQ(writer.len(), info.frame_len);
  EXPECT_EQ(memcmp(writer.data(), info.encoded_frame, info.frame_len), 0);
}

TEST_F(Testauto_check_sbp_observation_MsgBdsBcnav2Mt300,
       SendWrappedSbpMsgTThroughCppState) {
  auto info = get_test_msg_info();
  auto writer = info.get_frame_writer();

  sbp::State state{};
  state.set_writer(&writer);

  EXPECT_EQ(state.send_message(info.sender_id, SbpMsgBdsBcnav2Mt30,
                               info.test_msg_wrapped),
            SBP_OK);
  EXPECT_EQ(writer.len(), info.frame_len);
  EXPECT_EQ(memcmp(writer.data(), info.encoded_frame, info.frame_len), 0);
}

}  // namespace
