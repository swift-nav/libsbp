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
// spec/tests/yaml/swiftnav/sbp/observation/test_MsgGPSCnavMt30.yaml by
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

TEST(auto_check_sbp_observation_MsgGPSCnavMt30,
     test_auto_check_sbp_observation_MsgGPSCnavMt30) {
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

    sbp_callback_register(&sbp_state, SbpMsgGpsCnavMt30, &logging_callback,
                          &DUMMY_MEMORY_FOR_CALLBACKS, &n);

    u8 encoded_frame[] = {
        85,  152, 0,   128, 240, 93,  25,  9,   230, 103, 3,   0,   142,
        9,   0,   176, 61,  3,   0,   142, 9,   253, 1,   2,   240, 117,
        3,   0,   142, 9,   0,   0,   0,   176, 107, 98,  64,  63,  0,
        32,  197, 172, 0,   0,   0,   0,   0,   128, 71,  178, 0,   0,
        88,  48,  0,   0,   3,   178, 0,   0,   27,  178, 0,   128, 20,
        178, 31,  0,   0,   64,  50,  0,   0,   0,   50,  0,   0,   128,
        179, 0,   0,   0,   180, 0,   0,   176, 71,  0,   0,   128, 70,
        0,   0,   64,  200, 0,   0,   128, 199, 193, 30,
    };

    dummy_reset();

    sbp_msg_t test_msg;
    memset(&test_msg, 0, sizeof(test_msg));

    test_msg.gps_cnav_mt30.af0 = 0.0005000139062758535;

    test_msg.gps_cnav_mt30.af1 = -5.60262947146839e-12;

    test_msg.gps_cnav_mt30.af2 = 0.0;

    test_msg.gps_cnav_mt30.alpha0 = 1.1175870895385742e-08;

    test_msg.gps_cnav_mt30.alpha1 = 7.450580596923828e-09;

    test_msg.gps_cnav_mt30.alpha2 = -5.960464477539063e-08;

    test_msg.gps_cnav_mt30.alpha3 = -1.1920928955078125e-07;

    test_msg.gps_cnav_mt30.beta0 = 90112.0;

    test_msg.gps_cnav_mt30.beta1 = 16384.0;

    test_msg.gps_cnav_mt30.beta2 = -196608.0;

    test_msg.gps_cnav_mt30.beta3 = -65536.0;

    test_msg.gps_cnav_mt30.flags = 0;

    test_msg.gps_cnav_mt30.gd_valid = 31;

    test_msg.gps_cnav_mt30.isc_l1ca = 7.8580342233181e-10;

    test_msg.gps_cnav_mt30.isc_l2c = -7.62520357966423e-09;

    test_msg.gps_cnav_mt30.isc_l5i5 = -9.022187441587448e-09;

    test_msg.gps_cnav_mt30.isc_l5q5 = -8.64383764564991e-09;

    test_msg.gps_cnav_mt30.sid.code = 9;

    test_msg.gps_cnav_mt30.sid.sat = 25;

    test_msg.gps_cnav_mt30.t_msg.tow = 223206;

    test_msg.gps_cnav_mt30.t_msg.wn = 2446;

    test_msg.gps_cnav_mt30.tgd = -1.1612428352236748e-08;

    test_msg.gps_cnav_mt30.toc.tow = 226800;

    test_msg.gps_cnav_mt30.toc.wn = 2446;

    test_msg.gps_cnav_mt30.top.tow = 212400;

    test_msg.gps_cnav_mt30.top.wn = 2446;

    test_msg.gps_cnav_mt30.ura_ned0 = -3;

    test_msg.gps_cnav_mt30.ura_ned1 = 1;

    test_msg.gps_cnav_mt30.ura_ned2 = 2;

    sbp_message_send(&sbp_state, SbpMsgGpsCnavMt30, 61568, &test_msg,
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

    EXPECT_EQ(sbp_message_cmp(SbpMsgGpsCnavMt30, &last_msg.msg, &test_msg), 0)
        << "Sent and received messages did not compare equal";

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.af0 * 100 - 0.000500013906276 * 100),
              0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.af0, expected "
           "0.000500013906276, is "
        << last_msg.msg.gps_cnav_mt30.af0;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.af1 * 100 - -5.60262947147e-12 * 100),
              0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.af1, expected "
           "-5.60262947147e-12, is "
        << last_msg.msg.gps_cnav_mt30.af1;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.af2 * 100 - 0.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.af2, expected 0.0, "
           "is "
        << last_msg.msg.gps_cnav_mt30.af2;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha0 * 100 - 1.11758708954e-08 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha0, expected "
           "1.11758708954e-08, is "
        << last_msg.msg.gps_cnav_mt30.alpha0;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha1 * 100 - 7.45058059692e-09 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha1, expected "
           "7.45058059692e-09, is "
        << last_msg.msg.gps_cnav_mt30.alpha1;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha2 * 100 - -5.96046447754e-08 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha2, expected "
           "-5.96046447754e-08, is "
        << last_msg.msg.gps_cnav_mt30.alpha2;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha3 * 100 - -1.19209289551e-07 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha3, expected "
           "-1.19209289551e-07, is "
        << last_msg.msg.gps_cnav_mt30.alpha3;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta0 * 100 - 90112.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta0, expected "
           "90112.0, is "
        << last_msg.msg.gps_cnav_mt30.beta0;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta1 * 100 - 16384.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta1, expected "
           "16384.0, is "
        << last_msg.msg.gps_cnav_mt30.beta1;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta2 * 100 - -196608.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta2, expected "
           "-196608.0, is "
        << last_msg.msg.gps_cnav_mt30.beta2;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta3 * 100 - -65536.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta3, expected "
           "-65536.0, is "
        << last_msg.msg.gps_cnav_mt30.beta3;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.flags, 0)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.flags, expected 0, "
           "is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.flags;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.gd_valid, 31)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.gd_valid, expected "
           "31, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.gd_valid;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.isc_l1ca * 100 - 7.85803422332e-10 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l1ca, expected "
           "7.85803422332e-10, is "
        << last_msg.msg.gps_cnav_mt30.isc_l1ca;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.isc_l2c * 100 - -7.62520357966e-09 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l2c, expected "
           "-7.62520357966e-09, is "
        << last_msg.msg.gps_cnav_mt30.isc_l2c;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.isc_l5i5 * 100 - -9.02218744159e-09 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l5i5, expected "
           "-9.02218744159e-09, is "
        << last_msg.msg.gps_cnav_mt30.isc_l5i5;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.isc_l5q5 * 100 - -8.64383764565e-09 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l5q5, expected "
           "-8.64383764565e-09, is "
        << last_msg.msg.gps_cnav_mt30.isc_l5q5;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.sid.code, 9)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.sid.code, expected "
           "9, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.sid.code;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.sid.sat, 25)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.sid.sat, expected "
           "25, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.sid.sat;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.t_msg.tow, 223206)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.t_msg.tow, expected "
           "223206, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.t_msg.tow;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.t_msg.wn, 2446)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.t_msg.wn, expected "
           "2446, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.t_msg.wn;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.tgd * 100 - -1.16124283522e-08 * 100),
              0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.tgd, expected "
           "-1.16124283522e-08, is "
        << last_msg.msg.gps_cnav_mt30.tgd;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.toc.tow, 226800)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.toc.tow, expected "
           "226800, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.toc.tow;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.toc.wn, 2446)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.toc.wn, expected "
           "2446, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.toc.wn;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.top.tow, 212400)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.top.tow, expected "
           "212400, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.top.tow;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.top.wn, 2446)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.top.wn, expected "
           "2446, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.top.wn;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.ura_ned0, -3)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.ura_ned0, expected "
           "-3, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.ura_ned0;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.ura_ned1, 1)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.ura_ned1, expected "
           "1, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.ura_ned1;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.ura_ned2, 2)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.ura_ned2, expected "
           "2, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.ura_ned2;
  }
  // Test successful parsing of a message
  {
    // SBP parser state must be initialized before sbp_process is called.
    // We re-initialize before every test so that callbacks for the same message
    // types can be
    //  allocated multiple times across different tests.
    sbp_state_init(&sbp_state);

    sbp_state_set_io_context(&sbp_state, &DUMMY_MEMORY_FOR_IO);

    logging_reset();

    sbp_callback_register(&sbp_state, SbpMsgGpsCnavMt30, &logging_callback,
                          &DUMMY_MEMORY_FOR_CALLBACKS, &n);

    u8 encoded_frame[] = {
        85,  152, 0,   128, 240, 93,  5,   1,   236, 103, 3,   0,   142,
        9,   0,   176, 61,  3,   0,   142, 9,   254, 0,   3,   240, 117,
        3,   0,   142, 9,   0,   0,   0,   192, 95,  216, 32,  191, 0,
        64,  95,  44,  0,   0,   0,   0,   0,   0,   131, 177, 0,   0,
        16,  176, 0,   0,   205, 177, 0,   0,   0,   0,   0,   0,   0,
        0,   31,  0,   0,   64,  50,  0,   0,   0,   50,  0,   0,   128,
        179, 0,   0,   0,   180, 0,   0,   176, 71,  0,   0,   128, 70,
        0,   0,   64,  200, 0,   0,   128, 199, 245, 109,
    };

    dummy_reset();

    sbp_msg_t test_msg;
    memset(&test_msg, 0, sizeof(test_msg));

    test_msg.gps_cnav_mt30.af0 = -0.00012851876090280712;

    test_msg.gps_cnav_mt30.af1 = 3.1725733151688473e-12;

    test_msg.gps_cnav_mt30.af2 = 0.0;

    test_msg.gps_cnav_mt30.alpha0 = 1.1175870895385742e-08;

    test_msg.gps_cnav_mt30.alpha1 = 7.450580596923828e-09;

    test_msg.gps_cnav_mt30.alpha2 = -5.960464477539063e-08;

    test_msg.gps_cnav_mt30.alpha3 = -1.1920928955078125e-07;

    test_msg.gps_cnav_mt30.beta0 = 90112.0;

    test_msg.gps_cnav_mt30.beta1 = 16384.0;

    test_msg.gps_cnav_mt30.beta2 = -196608.0;

    test_msg.gps_cnav_mt30.beta3 = -65536.0;

    test_msg.gps_cnav_mt30.flags = 0;

    test_msg.gps_cnav_mt30.gd_valid = 31;

    test_msg.gps_cnav_mt30.isc_l1ca = -5.238689482212067e-10;

    test_msg.gps_cnav_mt30.isc_l2c = -5.966285243630409e-09;

    test_msg.gps_cnav_mt30.isc_l5i5 = 0.0;

    test_msg.gps_cnav_mt30.isc_l5q5 = 0.0;

    test_msg.gps_cnav_mt30.sid.code = 1;

    test_msg.gps_cnav_mt30.sid.sat = 5;

    test_msg.gps_cnav_mt30.t_msg.tow = 223212;

    test_msg.gps_cnav_mt30.t_msg.wn = 2446;

    test_msg.gps_cnav_mt30.tgd = -3.812601789832115e-09;

    test_msg.gps_cnav_mt30.toc.tow = 226800;

    test_msg.gps_cnav_mt30.toc.wn = 2446;

    test_msg.gps_cnav_mt30.top.tow = 212400;

    test_msg.gps_cnav_mt30.top.wn = 2446;

    test_msg.gps_cnav_mt30.ura_ned0 = -2;

    test_msg.gps_cnav_mt30.ura_ned1 = 0;

    test_msg.gps_cnav_mt30.ura_ned2 = 3;

    sbp_message_send(&sbp_state, SbpMsgGpsCnavMt30, 61568, &test_msg,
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

    EXPECT_EQ(sbp_message_cmp(SbpMsgGpsCnavMt30, &last_msg.msg, &test_msg), 0)
        << "Sent and received messages did not compare equal";

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.af0 * 100 - -0.000128518760903 * 100),
              0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.af0, expected "
           "-0.000128518760903, is "
        << last_msg.msg.gps_cnav_mt30.af0;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.af1 * 100 - 3.17257331517e-12 * 100),
              0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.af1, expected "
           "3.17257331517e-12, is "
        << last_msg.msg.gps_cnav_mt30.af1;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.af2 * 100 - 0.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.af2, expected 0.0, "
           "is "
        << last_msg.msg.gps_cnav_mt30.af2;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha0 * 100 - 1.11758708954e-08 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha0, expected "
           "1.11758708954e-08, is "
        << last_msg.msg.gps_cnav_mt30.alpha0;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha1 * 100 - 7.45058059692e-09 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha1, expected "
           "7.45058059692e-09, is "
        << last_msg.msg.gps_cnav_mt30.alpha1;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha2 * 100 - -5.96046447754e-08 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha2, expected "
           "-5.96046447754e-08, is "
        << last_msg.msg.gps_cnav_mt30.alpha2;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha3 * 100 - -1.19209289551e-07 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha3, expected "
           "-1.19209289551e-07, is "
        << last_msg.msg.gps_cnav_mt30.alpha3;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta0 * 100 - 90112.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta0, expected "
           "90112.0, is "
        << last_msg.msg.gps_cnav_mt30.beta0;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta1 * 100 - 16384.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta1, expected "
           "16384.0, is "
        << last_msg.msg.gps_cnav_mt30.beta1;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta2 * 100 - -196608.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta2, expected "
           "-196608.0, is "
        << last_msg.msg.gps_cnav_mt30.beta2;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta3 * 100 - -65536.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta3, expected "
           "-65536.0, is "
        << last_msg.msg.gps_cnav_mt30.beta3;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.flags, 0)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.flags, expected 0, "
           "is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.flags;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.gd_valid, 31)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.gd_valid, expected "
           "31, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.gd_valid;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.isc_l1ca * 100 - -5.23868948221e-10 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l1ca, expected "
           "-5.23868948221e-10, is "
        << last_msg.msg.gps_cnav_mt30.isc_l1ca;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.isc_l2c * 100 - -5.96628524363e-09 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l2c, expected "
           "-5.96628524363e-09, is "
        << last_msg.msg.gps_cnav_mt30.isc_l2c;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.isc_l5i5 * 100 - 0.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l5i5, expected "
           "0.0, is "
        << last_msg.msg.gps_cnav_mt30.isc_l5i5;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.isc_l5q5 * 100 - 0.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l5q5, expected "
           "0.0, is "
        << last_msg.msg.gps_cnav_mt30.isc_l5q5;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.sid.code, 1)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.sid.code, expected "
           "1, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.sid.code;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.sid.sat, 5)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.sid.sat, expected "
           "5, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.sid.sat;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.t_msg.tow, 223212)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.t_msg.tow, expected "
           "223212, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.t_msg.tow;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.t_msg.wn, 2446)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.t_msg.wn, expected "
           "2446, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.t_msg.wn;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.tgd * 100 - -3.81260178983e-09 * 100),
              0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.tgd, expected "
           "-3.81260178983e-09, is "
        << last_msg.msg.gps_cnav_mt30.tgd;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.toc.tow, 226800)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.toc.tow, expected "
           "226800, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.toc.tow;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.toc.wn, 2446)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.toc.wn, expected "
           "2446, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.toc.wn;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.top.tow, 212400)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.top.tow, expected "
           "212400, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.top.tow;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.top.wn, 2446)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.top.wn, expected "
           "2446, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.top.wn;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.ura_ned0, -2)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.ura_ned0, expected "
           "-2, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.ura_ned0;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.ura_ned1, 0)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.ura_ned1, expected "
           "0, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.ura_ned1;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.ura_ned2, 3)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.ura_ned2, expected "
           "3, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.ura_ned2;
  }
  // Test successful parsing of a message
  {
    // SBP parser state must be initialized before sbp_process is called.
    // We re-initialize before every test so that callbacks for the same message
    // types can be
    //  allocated multiple times across different tests.
    sbp_state_init(&sbp_state);

    sbp_state_set_io_context(&sbp_state, &DUMMY_MEMORY_FOR_IO);

    logging_reset();

    sbp_callback_register(&sbp_state, SbpMsgGpsCnavMt30, &logging_callback,
                          &DUMMY_MEMORY_FOR_CALLBACKS, &n);

    u8 encoded_frame[] = {
        85,  152, 0,   128, 240, 93, 12,  1,   248, 103, 3,  0,   142,
        9,   0,   176, 61,  3,   0,  142, 9,   252, 2,   1,  240, 117,
        3,   0,   142, 9,   0,   0,  0,   128, 87,  204, 16, 63,  0,
        0,   73,  171, 0,   0,   0,  0,   0,   128, 15,  50, 0,   0,
        0,   0,   0,   0,   158, 49, 0,   0,   143, 177, 0,  0,   151,
        177, 29,  0,   0,   64,  50, 0,   0,   0,   50,  0,  0,   128,
        179, 0,   0,   0,   180, 0,  0,   176, 71,  0,   0,  128, 70,
        0,   0,   64,  200, 0,   0,  128, 199, 176, 196,
    };

    dummy_reset();

    sbp_msg_t test_msg;
    memset(&test_msg, 0, sizeof(test_msg));

    test_msg.gps_cnav_mt30.af0 = 6.408008630387485e-05;

    test_msg.gps_cnav_mt30.af1 = -7.140954494389007e-13;

    test_msg.gps_cnav_mt30.af2 = 0.0;

    test_msg.gps_cnav_mt30.alpha0 = 1.1175870895385742e-08;

    test_msg.gps_cnav_mt30.alpha1 = 7.450580596923828e-09;

    test_msg.gps_cnav_mt30.alpha2 = -5.960464477539063e-08;

    test_msg.gps_cnav_mt30.alpha3 = -1.1920928955078125e-07;

    test_msg.gps_cnav_mt30.beta0 = 90112.0;

    test_msg.gps_cnav_mt30.beta1 = 16384.0;

    test_msg.gps_cnav_mt30.beta2 = -196608.0;

    test_msg.gps_cnav_mt30.beta3 = -65536.0;

    test_msg.gps_cnav_mt30.flags = 0;

    test_msg.gps_cnav_mt30.gd_valid = 29;

    test_msg.gps_cnav_mt30.isc_l1ca = 0.0;

    test_msg.gps_cnav_mt30.isc_l2c = 4.598405212163925e-09;

    test_msg.gps_cnav_mt30.isc_l5i5 = -4.16184775531292e-09;

    test_msg.gps_cnav_mt30.isc_l5q5 = -4.394678398966789e-09;

    test_msg.gps_cnav_mt30.sid.code = 1;

    test_msg.gps_cnav_mt30.sid.sat = 12;

    test_msg.gps_cnav_mt30.t_msg.tow = 223224;

    test_msg.gps_cnav_mt30.t_msg.wn = 2446;

    test_msg.gps_cnav_mt30.tgd = 8.352799341082573e-09;

    test_msg.gps_cnav_mt30.toc.tow = 226800;

    test_msg.gps_cnav_mt30.toc.wn = 2446;

    test_msg.gps_cnav_mt30.top.tow = 212400;

    test_msg.gps_cnav_mt30.top.wn = 2446;

    test_msg.gps_cnav_mt30.ura_ned0 = -4;

    test_msg.gps_cnav_mt30.ura_ned1 = 2;

    test_msg.gps_cnav_mt30.ura_ned2 = 1;

    sbp_message_send(&sbp_state, SbpMsgGpsCnavMt30, 61568, &test_msg,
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

    EXPECT_EQ(sbp_message_cmp(SbpMsgGpsCnavMt30, &last_msg.msg, &test_msg), 0)
        << "Sent and received messages did not compare equal";

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.af0 * 100 - 6.40800863039e-05 * 100),
              0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.af0, expected "
           "6.40800863039e-05, is "
        << last_msg.msg.gps_cnav_mt30.af0;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.af1 * 100 - -7.14095449439e-13 * 100),
              0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.af1, expected "
           "-7.14095449439e-13, is "
        << last_msg.msg.gps_cnav_mt30.af1;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.af2 * 100 - 0.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.af2, expected 0.0, "
           "is "
        << last_msg.msg.gps_cnav_mt30.af2;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha0 * 100 - 1.11758708954e-08 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha0, expected "
           "1.11758708954e-08, is "
        << last_msg.msg.gps_cnav_mt30.alpha0;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha1 * 100 - 7.45058059692e-09 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha1, expected "
           "7.45058059692e-09, is "
        << last_msg.msg.gps_cnav_mt30.alpha1;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha2 * 100 - -5.96046447754e-08 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha2, expected "
           "-5.96046447754e-08, is "
        << last_msg.msg.gps_cnav_mt30.alpha2;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.alpha3 * 100 - -1.19209289551e-07 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.alpha3, expected "
           "-1.19209289551e-07, is "
        << last_msg.msg.gps_cnav_mt30.alpha3;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta0 * 100 - 90112.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta0, expected "
           "90112.0, is "
        << last_msg.msg.gps_cnav_mt30.beta0;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta1 * 100 - 16384.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta1, expected "
           "16384.0, is "
        << last_msg.msg.gps_cnav_mt30.beta1;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta2 * 100 - -196608.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta2, expected "
           "-196608.0, is "
        << last_msg.msg.gps_cnav_mt30.beta2;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.beta3 * 100 - -65536.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.beta3, expected "
           "-65536.0, is "
        << last_msg.msg.gps_cnav_mt30.beta3;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.flags, 0)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.flags, expected 0, "
           "is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.flags;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.gd_valid, 29)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.gd_valid, expected "
           "29, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.gd_valid;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.isc_l1ca * 100 - 0.0 * 100), 0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l1ca, expected "
           "0.0, is "
        << last_msg.msg.gps_cnav_mt30.isc_l1ca;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.isc_l2c * 100 - 4.59840521216e-09 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l2c, expected "
           "4.59840521216e-09, is "
        << last_msg.msg.gps_cnav_mt30.isc_l2c;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.isc_l5i5 * 100 - -4.16184775531e-09 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l5i5, expected "
           "-4.16184775531e-09, is "
        << last_msg.msg.gps_cnav_mt30.isc_l5i5;

    EXPECT_LE(
        (last_msg.msg.gps_cnav_mt30.isc_l5q5 * 100 - -4.39467839897e-09 * 100),
        0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.isc_l5q5, expected "
           "-4.39467839897e-09, is "
        << last_msg.msg.gps_cnav_mt30.isc_l5q5;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.sid.code, 1)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.sid.code, expected "
           "1, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.sid.code;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.sid.sat, 12)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.sid.sat, expected "
           "12, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.sid.sat;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.t_msg.tow, 223224)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.t_msg.tow, expected "
           "223224, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.t_msg.tow;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.t_msg.wn, 2446)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.t_msg.wn, expected "
           "2446, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.t_msg.wn;

    EXPECT_LE((last_msg.msg.gps_cnav_mt30.tgd * 100 - 8.35279934108e-09 * 100),
              0.05)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.tgd, expected "
           "8.35279934108e-09, is "
        << last_msg.msg.gps_cnav_mt30.tgd;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.toc.tow, 226800)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.toc.tow, expected "
           "226800, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.toc.tow;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.toc.wn, 2446)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.toc.wn, expected "
           "2446, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.toc.wn;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.top.tow, 212400)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.top.tow, expected "
           "212400, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.top.tow;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.top.wn, 2446)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.top.wn, expected "
           "2446, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.top.wn;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.ura_ned0, -4)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.ura_ned0, expected "
           "-4, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.ura_ned0;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.ura_ned1, 2)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.ura_ned1, expected "
           "2, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.ura_ned1;

    EXPECT_EQ(last_msg.msg.gps_cnav_mt30.ura_ned2, 1)
        << "incorrect value for last_msg.msg.gps_cnav_mt30.ura_ned2, expected "
           "1, is "
        << (int64_t)last_msg.msg.gps_cnav_mt30.ura_ned2;
  }
}

}  // namespace
