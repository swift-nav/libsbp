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
#include <libsbp/observation.h>
#include <libsbp/sbp.h>
#include <stdio.h>   // for debugging
#include <stdlib.h>  // for malloc
#include "test_utils.h"

using namespace utils;
using namespace utils::io;
using namespace utils::logging;

namespace {

TEST(auto_check_sbp_observation_MsgBdsBcnav2Mt30,
     test_auto_check_sbp_observation_MsgBdsBcnav2Mt30) {
  sbp_msg_callbacks_node_t n;

  // State of the SBP message parser.
  sbp_state_t sbp_state;

  //
  // Run tests:
  //
  // Test successful parsing of a message
  {
    // SBP parser state must be initialized before sbp_process is called.
    // We re-initialize before every test so that callbacks for the same message
    // types can be
    //  allocated multiple times across different tests.
    sbp_state_init(&sbp_state);

    sbp_state_set_io_context(&sbp_state, &DUMMY_MEMORY_FOR_IO);

    logging_reset();

    sbp_callback_register(&sbp_state, SbpMsgBdsBcnav2Mt30, &logging_callback,
                          &DUMMY_MEMORY_FOR_CALLBACKS, &n);

    u8 encoded_frame[] = {
        85,  154, 0,   128, 240, 80,  30,  47,  241, 103, 3,   0,  142,
        9,   0,   0,   2,   238, 103, 3,   0,   142, 9,   189, 55, 6,
        186, 0,   236, 47,  45,  0,   0,   0,   0,   105, 1,   0,  0,
        83,  178, 0,   0,   52,  177, 0,   0,   202, 49,  7,   0,  0,
        205, 65,  0,   0,   24,  192, 0,   0,   144, 64,  0,   0,  72,
        64,  0,   0,   200, 192, 0,   0,   160, 63,  0,   0,   96, 191,
        0,   0,   0,   63,  0,   0,   208, 191, 61,  202,
    };

    dummy_reset();

    sbp_msg_t test_msg;
    memset(&test_msg, 0, sizeof(test_msg));

    test_msg.bds_bcnav2_mt30.a0 = -0.0005119999987073243;

    test_msg.bds_bcnav2_mt30.a1 = 1.000000082740371e-11;

    test_msg.bds_bcnav2_mt30.a2 = 0.0;

    test_msg.bds_bcnav2_mt30.alpha1 = 25.625;

    test_msg.bds_bcnav2_mt30.alpha2 = -2.375;

    test_msg.bds_bcnav2_mt30.alpha3 = 4.5;

    test_msg.bds_bcnav2_mt30.alpha4 = 3.125;

    test_msg.bds_bcnav2_mt30.alpha5 = -6.25;

    test_msg.bds_bcnav2_mt30.alpha6 = 1.25;

    test_msg.bds_bcnav2_mt30.alpha7 = -0.875;

    test_msg.bds_bcnav2_mt30.alpha8 = 0.5;

    test_msg.bds_bcnav2_mt30.alpha9 = -1.625;

    test_msg.bds_bcnav2_mt30.gd_valid = 7;

    test_msg.bds_bcnav2_mt30.health = 0;

    test_msg.bds_bcnav2_mt30.integrity = 0;

    test_msg.bds_bcnav2_mt30.iodc = 361;

    test_msg.bds_bcnav2_mt30.isc_b2ad = -2.6193447411060333e-09;

    test_msg.bds_bcnav2_mt30.sid.code = 47;

    test_msg.bds_bcnav2_mt30.sid.sat = 30;

    test_msg.bds_bcnav2_mt30.sismai = 2;

    test_msg.bds_bcnav2_mt30.t_msg.tow = 223217;

    test_msg.bds_bcnav2_mt30.t_msg.wn = 2446;

    test_msg.bds_bcnav2_mt30.tgd_b1cp = 5.878973752260208e-09;

    test_msg.bds_bcnav2_mt30.tgd_b2ap = -1.2281816452741623e-08;

    test_msg.bds_bcnav2_mt30.toc.tow = 223214;

    test_msg.bds_bcnav2_mt30.toc.wn = 2446;

    sbp_message_send(&sbp_state, SbpMsgBdsBcnav2Mt30, 61568, &test_msg,
                     &dummy_write);

    EXPECT_EQ(dummy_wr, sizeof(encoded_frame))
        << "not enough data was written to dummy_buff (expected: "
        << sizeof(encoded_frame) << ", actual: " << dummy_wr << ")";
    EXPECT_EQ(memcmp(dummy_buff, encoded_frame, sizeof(encoded_frame)), 0)
        << "frame was not encoded properly";

    while (dummy_rd < dummy_wr) {
      EXPECT_GE(sbp_process(&sbp_state, &dummy_read), SBP_OK)
          << "sbp_process threw an error!";
    }

    EXPECT_EQ(last_msg.n_callbacks_logged, 1)
        << "msg_callback: one callback should have been logged";
    EXPECT_EQ(last_msg.sender_id, 61568)
        << "msg_callback: sender_id decoded incorrectly";

    EXPECT_EQ(sbp_message_cmp(SbpMsgBdsBcnav2Mt30, &last_msg.msg, &test_msg), 0)
        << "Sent and received messages did not compare equal";

    EXPECT_LE(
        (last_msg.msg.bds_bcnav2_mt30.a0 * 100 - -0.000511999998707 * 100),
        0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.a0, expected "
           "-0.000511999998707, is "
        << last_msg.msg.bds_bcnav2_mt30.a0;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.a1 * 100 - 1.00000008274e-11 * 100),
              0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.a1, expected "
           "1.00000008274e-11, is "
        << last_msg.msg.bds_bcnav2_mt30.a1;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.a2 * 100 - 0.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.a2, expected 0.0, "
           "is "
        << last_msg.msg.bds_bcnav2_mt30.a2;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.alpha1 * 100 - 25.625 * 100), 0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.alpha1, expected "
           "25.625, is "
        << last_msg.msg.bds_bcnav2_mt30.alpha1;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.alpha2 * 100 - -2.375 * 100), 0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.alpha2, expected "
           "-2.375, is "
        << last_msg.msg.bds_bcnav2_mt30.alpha2;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.alpha3 * 100 - 4.5 * 100), 0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.alpha3, expected "
           "4.5, is "
        << last_msg.msg.bds_bcnav2_mt30.alpha3;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.alpha4 * 100 - 3.125 * 100), 0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.alpha4, expected "
           "3.125, is "
        << last_msg.msg.bds_bcnav2_mt30.alpha4;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.alpha5 * 100 - -6.25 * 100), 0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.alpha5, expected "
           "-6.25, is "
        << last_msg.msg.bds_bcnav2_mt30.alpha5;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.alpha6 * 100 - 1.25 * 100), 0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.alpha6, expected "
           "1.25, is "
        << last_msg.msg.bds_bcnav2_mt30.alpha6;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.alpha7 * 100 - -0.875 * 100), 0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.alpha7, expected "
           "-0.875, is "
        << last_msg.msg.bds_bcnav2_mt30.alpha7;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.alpha8 * 100 - 0.5 * 100), 0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.alpha8, expected "
           "0.5, is "
        << last_msg.msg.bds_bcnav2_mt30.alpha8;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.alpha9 * 100 - -1.625 * 100), 0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.alpha9, expected "
           "-1.625, is "
        << last_msg.msg.bds_bcnav2_mt30.alpha9;

    EXPECT_EQ(last_msg.msg.bds_bcnav2_mt30.gd_valid, 7)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.gd_valid, "
           "expected 7, is "
        << (int64_t)last_msg.msg.bds_bcnav2_mt30.gd_valid;

    EXPECT_EQ(last_msg.msg.bds_bcnav2_mt30.health, 0)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.health, expected "
           "0, is "
        << (int64_t)last_msg.msg.bds_bcnav2_mt30.health;

    EXPECT_EQ(last_msg.msg.bds_bcnav2_mt30.integrity, 0)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.integrity, "
           "expected 0, is "
        << (int64_t)last_msg.msg.bds_bcnav2_mt30.integrity;

    EXPECT_EQ(last_msg.msg.bds_bcnav2_mt30.iodc, 361)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.iodc, expected "
           "361, is "
        << (int64_t)last_msg.msg.bds_bcnav2_mt30.iodc;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.isc_b2ad * 100 -
               -2.61934474111e-09 * 100),
              0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.isc_b2ad, "
           "expected -2.61934474111e-09, is "
        << last_msg.msg.bds_bcnav2_mt30.isc_b2ad;

    EXPECT_EQ(last_msg.msg.bds_bcnav2_mt30.sid.code, 47)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.sid.code, "
           "expected 47, is "
        << (int64_t)last_msg.msg.bds_bcnav2_mt30.sid.code;

    EXPECT_EQ(last_msg.msg.bds_bcnav2_mt30.sid.sat, 30)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.sid.sat, expected "
           "30, is "
        << (int64_t)last_msg.msg.bds_bcnav2_mt30.sid.sat;

    EXPECT_EQ(last_msg.msg.bds_bcnav2_mt30.sismai, 2)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.sismai, expected "
           "2, is "
        << (int64_t)last_msg.msg.bds_bcnav2_mt30.sismai;

    EXPECT_EQ(last_msg.msg.bds_bcnav2_mt30.t_msg.tow, 223217)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.t_msg.tow, "
           "expected 223217, is "
        << (int64_t)last_msg.msg.bds_bcnav2_mt30.t_msg.tow;

    EXPECT_EQ(last_msg.msg.bds_bcnav2_mt30.t_msg.wn, 2446)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.t_msg.wn, "
           "expected 2446, is "
        << (int64_t)last_msg.msg.bds_bcnav2_mt30.t_msg.wn;

    EXPECT_LE(
        (last_msg.msg.bds_bcnav2_mt30.tgd_b1cp * 100 - 5.87897375226e-09 * 100),
        0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.tgd_b1cp, "
           "expected 5.87897375226e-09, is "
        << last_msg.msg.bds_bcnav2_mt30.tgd_b1cp;

    EXPECT_LE((last_msg.msg.bds_bcnav2_mt30.tgd_b2ap * 100 -
               -1.22818164527e-08 * 100),
              0.05)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.tgd_b2ap, "
           "expected -1.22818164527e-08, is "
        << last_msg.msg.bds_bcnav2_mt30.tgd_b2ap;

    EXPECT_EQ(last_msg.msg.bds_bcnav2_mt30.toc.tow, 223214)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.toc.tow, expected "
           "223214, is "
        << (int64_t)last_msg.msg.bds_bcnav2_mt30.toc.tow;

    EXPECT_EQ(last_msg.msg.bds_bcnav2_mt30.toc.wn, 2446)
        << "incorrect value for last_msg.msg.bds_bcnav2_mt30.toc.wn, expected "
           "2446, is "
        << (int64_t)last_msg.msg.bds_bcnav2_mt30.toc.wn;
  }
}

}  // namespace
