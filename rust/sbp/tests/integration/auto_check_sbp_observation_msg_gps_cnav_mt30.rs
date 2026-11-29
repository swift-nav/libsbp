//
// Copyright (C) 2019-2021 Swift Navigation Inc.
// Contact: https://support.swiftnav.com
//
// This source is subject to the license found in the file 'LICENSE' which must
// be distributed together with this source. All other rights reserved.
//
// THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
// EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
// WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.

// This file was auto-generated from spec/tests/yaml/swiftnav/sbp/observation/test_MsgGPSCnavMt30.yaml by generate.py. Do not modify by hand!

use crate::*;

/// Tests [`sbp::iter_messages`], from payload into SBP messages
///
/// Asserts:
/// -   SBP fields equates to that of the field
/// -   Payload is identical
#[test]
fn test_auto_check_sbp_observation_msg_gps_cnav_mt30() {
    {
        let mut payload = Cursor::new(vec![
            85, 152, 0, 128, 240, 93, 25, 9, 230, 103, 3, 0, 142, 9, 0, 176, 61, 3, 0, 142, 9, 253,
            1, 2, 240, 117, 3, 0, 142, 9, 0, 0, 0, 176, 107, 98, 64, 63, 0, 32, 197, 172, 0, 0, 0,
            0, 0, 128, 71, 178, 0, 0, 88, 48, 0, 0, 3, 178, 0, 0, 27, 178, 0, 128, 20, 178, 31, 0,
            0, 64, 50, 0, 0, 0, 50, 0, 0, 128, 179, 0, 0, 0, 180, 0, 0, 176, 71, 0, 0, 128, 70, 0,
            0, 64, 200, 0, 0, 128, 199, 193, 30,
        ]);

        // Test the round trip payload parsing
        let sbp_msg = {
            let mut msgs = iter_messages(&mut payload);
            msgs.next()
                .expect("no message found")
                .expect("failed to parse message")
        };
        match &sbp_msg {
            sbp::messages::Sbp::MsgGpsCnavMt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x98,
                    "Incorrect message type, expected 0x98, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.af0.almost_eq(5.00013906275853515e-04),
                    "incorrect value for af0, expected 5.00013906275853515e-04, is {:e}",
                    msg.af0
                );
                assert!(
                    msg.af1.almost_eq(-5.60262947146838997e-12),
                    "incorrect value for af1, expected -5.60262947146838997e-12, is {:e}",
                    msg.af1
                );
                assert!(
                    msg.af2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for af2, expected 0.00000000000000000e+00, is {:e}",
                    msg.af2
                );
                assert!(
                    msg.alpha0.almost_eq(1.11758708953857422e-08),
                    "incorrect value for alpha0, expected 1.11758708953857422e-08, is {:e}",
                    msg.alpha0
                );
                assert!(
                    msg.alpha1.almost_eq(7.45058059692382812e-09),
                    "incorrect value for alpha1, expected 7.45058059692382812e-09, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-5.96046447753906250e-08),
                    "incorrect value for alpha2, expected -5.96046447753906250e-08, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(-1.19209289550781250e-07),
                    "incorrect value for alpha3, expected -1.19209289550781250e-07, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.beta0.almost_eq(9.01120000000000000e+04),
                    "incorrect value for beta0, expected 9.01120000000000000e+04, is {:e}",
                    msg.beta0
                );
                assert!(
                    msg.beta1.almost_eq(1.63840000000000000e+04),
                    "incorrect value for beta1, expected 1.63840000000000000e+04, is {:e}",
                    msg.beta1
                );
                assert!(
                    msg.beta2.almost_eq(-1.96608000000000000e+05),
                    "incorrect value for beta2, expected -1.96608000000000000e+05, is {:e}",
                    msg.beta2
                );
                assert!(
                    msg.beta3.almost_eq(-6.55360000000000000e+04),
                    "incorrect value for beta3, expected -6.55360000000000000e+04, is {:e}",
                    msg.beta3
                );
                assert_eq!(
                    msg.flags, 0,
                    "incorrect value for flags, expected 0, is {}",
                    msg.flags
                );
                assert_eq!(
                    msg.gd_valid, 31,
                    "incorrect value for gd_valid, expected 31, is {}",
                    msg.gd_valid
                );
                assert!(
                    msg.isc_l1ca.almost_eq(7.85803422331809998e-10),
                    "incorrect value for isc_l1ca, expected 7.85803422331809998e-10, is {:e}",
                    msg.isc_l1ca
                );
                assert!(
                    msg.isc_l2c.almost_eq(-7.62520357966423035e-09),
                    "incorrect value for isc_l2c, expected -7.62520357966423035e-09, is {:e}",
                    msg.isc_l2c
                );
                assert!(
                    msg.isc_l5i5.almost_eq(-9.02218744158744812e-09),
                    "incorrect value for isc_l5i5, expected -9.02218744158744812e-09, is {:e}",
                    msg.isc_l5i5
                );
                assert!(
                    msg.isc_l5q5.almost_eq(-8.64383764564990997e-09),
                    "incorrect value for isc_l5q5, expected -8.64383764564990997e-09, is {:e}",
                    msg.isc_l5q5
                );
                assert_eq!(
                    msg.sid.code, 9,
                    "incorrect value for sid.code, expected 9, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 25,
                    "incorrect value for sid.sat, expected 25, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.t_msg.tow, 223206,
                    "incorrect value for t_msg.tow, expected 223206, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd.almost_eq(-1.16124283522367477e-08),
                    "incorrect value for tgd, expected -1.16124283522367477e-08, is {:e}",
                    msg.tgd
                );
                assert_eq!(
                    msg.toc.tow, 226800,
                    "incorrect value for toc.tow, expected 226800, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
                assert_eq!(
                    msg.top.tow, 212400,
                    "incorrect value for top.tow, expected 212400, is {}",
                    msg.top.tow
                );
                assert_eq!(
                    msg.top.wn, 2446,
                    "incorrect value for top.wn, expected 2446, is {}",
                    msg.top.wn
                );
                assert_eq!(
                    msg.ura_ned0, -3,
                    "incorrect value for ura_ned0, expected -3, is {}",
                    msg.ura_ned0
                );
                assert_eq!(
                    msg.ura_ned1, 1,
                    "incorrect value for ura_ned1, expected 1, is {}",
                    msg.ura_ned1
                );
                assert_eq!(
                    msg.ura_ned2, 2,
                    "incorrect value for ura_ned2, expected 2, is {}",
                    msg.ura_ned2
                );
            }
            _ => panic!("Invalid message type! Expected a MsgGPSCnavMt30"),
        };
        let frame = sbp::to_vec(&sbp_msg).unwrap();
        assert_eq!(frame, payload.into_inner());
    }
    {
        let mut payload = Cursor::new(vec![
            85, 152, 0, 128, 240, 93, 5, 1, 236, 103, 3, 0, 142, 9, 0, 176, 61, 3, 0, 142, 9, 254,
            0, 3, 240, 117, 3, 0, 142, 9, 0, 0, 0, 192, 95, 216, 32, 191, 0, 64, 95, 44, 0, 0, 0,
            0, 0, 0, 131, 177, 0, 0, 16, 176, 0, 0, 205, 177, 0, 0, 0, 0, 0, 0, 0, 0, 31, 0, 0, 64,
            50, 0, 0, 0, 50, 0, 0, 128, 179, 0, 0, 0, 180, 0, 0, 176, 71, 0, 0, 128, 70, 0, 0, 64,
            200, 0, 0, 128, 199, 245, 109,
        ]);

        // Test the round trip payload parsing
        let sbp_msg = {
            let mut msgs = iter_messages(&mut payload);
            msgs.next()
                .expect("no message found")
                .expect("failed to parse message")
        };
        match &sbp_msg {
            sbp::messages::Sbp::MsgGpsCnavMt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x98,
                    "Incorrect message type, expected 0x98, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.af0.almost_eq(-1.28518760902807117e-04),
                    "incorrect value for af0, expected -1.28518760902807117e-04, is {:e}",
                    msg.af0
                );
                assert!(
                    msg.af1.almost_eq(3.17257331516884733e-12),
                    "incorrect value for af1, expected 3.17257331516884733e-12, is {:e}",
                    msg.af1
                );
                assert!(
                    msg.af2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for af2, expected 0.00000000000000000e+00, is {:e}",
                    msg.af2
                );
                assert!(
                    msg.alpha0.almost_eq(1.11758708953857422e-08),
                    "incorrect value for alpha0, expected 1.11758708953857422e-08, is {:e}",
                    msg.alpha0
                );
                assert!(
                    msg.alpha1.almost_eq(7.45058059692382812e-09),
                    "incorrect value for alpha1, expected 7.45058059692382812e-09, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-5.96046447753906250e-08),
                    "incorrect value for alpha2, expected -5.96046447753906250e-08, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(-1.19209289550781250e-07),
                    "incorrect value for alpha3, expected -1.19209289550781250e-07, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.beta0.almost_eq(9.01120000000000000e+04),
                    "incorrect value for beta0, expected 9.01120000000000000e+04, is {:e}",
                    msg.beta0
                );
                assert!(
                    msg.beta1.almost_eq(1.63840000000000000e+04),
                    "incorrect value for beta1, expected 1.63840000000000000e+04, is {:e}",
                    msg.beta1
                );
                assert!(
                    msg.beta2.almost_eq(-1.96608000000000000e+05),
                    "incorrect value for beta2, expected -1.96608000000000000e+05, is {:e}",
                    msg.beta2
                );
                assert!(
                    msg.beta3.almost_eq(-6.55360000000000000e+04),
                    "incorrect value for beta3, expected -6.55360000000000000e+04, is {:e}",
                    msg.beta3
                );
                assert_eq!(
                    msg.flags, 0,
                    "incorrect value for flags, expected 0, is {}",
                    msg.flags
                );
                assert_eq!(
                    msg.gd_valid, 31,
                    "incorrect value for gd_valid, expected 31, is {}",
                    msg.gd_valid
                );
                assert!(
                    msg.isc_l1ca.almost_eq(-5.23868948221206665e-10),
                    "incorrect value for isc_l1ca, expected -5.23868948221206665e-10, is {:e}",
                    msg.isc_l1ca
                );
                assert!(
                    msg.isc_l2c.almost_eq(-5.96628524363040924e-09),
                    "incorrect value for isc_l2c, expected -5.96628524363040924e-09, is {:e}",
                    msg.isc_l2c
                );
                assert!(
                    msg.isc_l5i5.almost_eq(0.00000000000000000e+00),
                    "incorrect value for isc_l5i5, expected 0.00000000000000000e+00, is {:e}",
                    msg.isc_l5i5
                );
                assert!(
                    msg.isc_l5q5.almost_eq(0.00000000000000000e+00),
                    "incorrect value for isc_l5q5, expected 0.00000000000000000e+00, is {:e}",
                    msg.isc_l5q5
                );
                assert_eq!(
                    msg.sid.code, 1,
                    "incorrect value for sid.code, expected 1, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 5,
                    "incorrect value for sid.sat, expected 5, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.t_msg.tow, 223212,
                    "incorrect value for t_msg.tow, expected 223212, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd.almost_eq(-3.81260178983211517e-09),
                    "incorrect value for tgd, expected -3.81260178983211517e-09, is {:e}",
                    msg.tgd
                );
                assert_eq!(
                    msg.toc.tow, 226800,
                    "incorrect value for toc.tow, expected 226800, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
                assert_eq!(
                    msg.top.tow, 212400,
                    "incorrect value for top.tow, expected 212400, is {}",
                    msg.top.tow
                );
                assert_eq!(
                    msg.top.wn, 2446,
                    "incorrect value for top.wn, expected 2446, is {}",
                    msg.top.wn
                );
                assert_eq!(
                    msg.ura_ned0, -2,
                    "incorrect value for ura_ned0, expected -2, is {}",
                    msg.ura_ned0
                );
                assert_eq!(
                    msg.ura_ned1, 0,
                    "incorrect value for ura_ned1, expected 0, is {}",
                    msg.ura_ned1
                );
                assert_eq!(
                    msg.ura_ned2, 3,
                    "incorrect value for ura_ned2, expected 3, is {}",
                    msg.ura_ned2
                );
            }
            _ => panic!("Invalid message type! Expected a MsgGPSCnavMt30"),
        };
        let frame = sbp::to_vec(&sbp_msg).unwrap();
        assert_eq!(frame, payload.into_inner());
    }
    {
        let mut payload = Cursor::new(vec![
            85, 152, 0, 128, 240, 93, 12, 1, 248, 103, 3, 0, 142, 9, 0, 176, 61, 3, 0, 142, 9, 252,
            2, 1, 240, 117, 3, 0, 142, 9, 0, 0, 0, 128, 87, 204, 16, 63, 0, 0, 73, 171, 0, 0, 0, 0,
            0, 128, 15, 50, 0, 0, 0, 0, 0, 0, 158, 49, 0, 0, 143, 177, 0, 0, 151, 177, 29, 0, 0,
            64, 50, 0, 0, 0, 50, 0, 0, 128, 179, 0, 0, 0, 180, 0, 0, 176, 71, 0, 0, 128, 70, 0, 0,
            64, 200, 0, 0, 128, 199, 176, 196,
        ]);

        // Test the round trip payload parsing
        let sbp_msg = {
            let mut msgs = iter_messages(&mut payload);
            msgs.next()
                .expect("no message found")
                .expect("failed to parse message")
        };
        match &sbp_msg {
            sbp::messages::Sbp::MsgGpsCnavMt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x98,
                    "Incorrect message type, expected 0x98, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.af0.almost_eq(6.40800863038748503e-05),
                    "incorrect value for af0, expected 6.40800863038748503e-05, is {:e}",
                    msg.af0
                );
                assert!(
                    msg.af1.almost_eq(-7.14095449438900687e-13),
                    "incorrect value for af1, expected -7.14095449438900687e-13, is {:e}",
                    msg.af1
                );
                assert!(
                    msg.af2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for af2, expected 0.00000000000000000e+00, is {:e}",
                    msg.af2
                );
                assert!(
                    msg.alpha0.almost_eq(1.11758708953857422e-08),
                    "incorrect value for alpha0, expected 1.11758708953857422e-08, is {:e}",
                    msg.alpha0
                );
                assert!(
                    msg.alpha1.almost_eq(7.45058059692382812e-09),
                    "incorrect value for alpha1, expected 7.45058059692382812e-09, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-5.96046447753906250e-08),
                    "incorrect value for alpha2, expected -5.96046447753906250e-08, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(-1.19209289550781250e-07),
                    "incorrect value for alpha3, expected -1.19209289550781250e-07, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.beta0.almost_eq(9.01120000000000000e+04),
                    "incorrect value for beta0, expected 9.01120000000000000e+04, is {:e}",
                    msg.beta0
                );
                assert!(
                    msg.beta1.almost_eq(1.63840000000000000e+04),
                    "incorrect value for beta1, expected 1.63840000000000000e+04, is {:e}",
                    msg.beta1
                );
                assert!(
                    msg.beta2.almost_eq(-1.96608000000000000e+05),
                    "incorrect value for beta2, expected -1.96608000000000000e+05, is {:e}",
                    msg.beta2
                );
                assert!(
                    msg.beta3.almost_eq(-6.55360000000000000e+04),
                    "incorrect value for beta3, expected -6.55360000000000000e+04, is {:e}",
                    msg.beta3
                );
                assert_eq!(
                    msg.flags, 0,
                    "incorrect value for flags, expected 0, is {}",
                    msg.flags
                );
                assert_eq!(
                    msg.gd_valid, 29,
                    "incorrect value for gd_valid, expected 29, is {}",
                    msg.gd_valid
                );
                assert!(
                    msg.isc_l1ca.almost_eq(0.00000000000000000e+00),
                    "incorrect value for isc_l1ca, expected 0.00000000000000000e+00, is {:e}",
                    msg.isc_l1ca
                );
                assert!(
                    msg.isc_l2c.almost_eq(4.59840521216392517e-09),
                    "incorrect value for isc_l2c, expected 4.59840521216392517e-09, is {:e}",
                    msg.isc_l2c
                );
                assert!(
                    msg.isc_l5i5.almost_eq(-4.16184775531291962e-09),
                    "incorrect value for isc_l5i5, expected -4.16184775531291962e-09, is {:e}",
                    msg.isc_l5i5
                );
                assert!(
                    msg.isc_l5q5.almost_eq(-4.39467839896678925e-09),
                    "incorrect value for isc_l5q5, expected -4.39467839896678925e-09, is {:e}",
                    msg.isc_l5q5
                );
                assert_eq!(
                    msg.sid.code, 1,
                    "incorrect value for sid.code, expected 1, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 12,
                    "incorrect value for sid.sat, expected 12, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.t_msg.tow, 223224,
                    "incorrect value for t_msg.tow, expected 223224, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd.almost_eq(8.35279934108257294e-09),
                    "incorrect value for tgd, expected 8.35279934108257294e-09, is {:e}",
                    msg.tgd
                );
                assert_eq!(
                    msg.toc.tow, 226800,
                    "incorrect value for toc.tow, expected 226800, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
                assert_eq!(
                    msg.top.tow, 212400,
                    "incorrect value for top.tow, expected 212400, is {}",
                    msg.top.tow
                );
                assert_eq!(
                    msg.top.wn, 2446,
                    "incorrect value for top.wn, expected 2446, is {}",
                    msg.top.wn
                );
                assert_eq!(
                    msg.ura_ned0, -4,
                    "incorrect value for ura_ned0, expected -4, is {}",
                    msg.ura_ned0
                );
                assert_eq!(
                    msg.ura_ned1, 2,
                    "incorrect value for ura_ned1, expected 2, is {}",
                    msg.ura_ned1
                );
                assert_eq!(
                    msg.ura_ned2, 1,
                    "incorrect value for ura_ned2, expected 1, is {}",
                    msg.ura_ned2
                );
            }
            _ => panic!("Invalid message type! Expected a MsgGPSCnavMt30"),
        };
        let frame = sbp::to_vec(&sbp_msg).unwrap();
        assert_eq!(frame, payload.into_inner());
    }
}

/// Tests [`sbp::json::iter_messages`] for JSON payload -> SBP message
/// and [`sbp::json::iter_messages_from_fields`] for JSON fields -> SBP message.
///
/// Asserts:
/// -   SBP message constructed via payload is identical to from fields
/// -   SBP fields equates to that of the field
/// -   Payload is identical
#[test]
#[cfg(feature = "json")]
fn test_json2sbp_auto_check_sbp_observation_msg_gps_cnav_mt30() {
    {
        let json_input = r#"{"preamble": 85, "msg_type": 152, "sender": 61568, "length": 93, "payload": "GQnmZwMAjgkAsD0DAI4J/QEC8HUDAI4JAAAAsGtiQD8AIMWsAAAAAACAR7IAAFgwAAADsgAAG7IAgBSyHwAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDH", "crc": 7873, "sid": {"sat": 25, "code": 9}, "t_msg": {"tow": 223206, "wn": 2446}, "flags": 0, "top": {"tow": 212400, "wn": 2446}, "ura_ned0": -3, "ura_ned1": 1, "ura_ned2": 2, "toc": {"tow": 226800, "wn": 2446}, "af0": 0.0005000139062758535, "af1": -5.60262947146839e-12, "af2": 0.0, "tgd": -1.1612428352236748e-08, "isc_l1ca": 7.8580342233181e-10, "isc_l2c": -7.62520357966423e-09, "isc_l5i5": -9.022187441587448e-09, "isc_l5q5": -8.64383764564991e-09, "gd_valid": 31, "alpha0": 1.1175870895385742e-08, "alpha1": 7.450580596923828e-09, "alpha2": -5.960464477539063e-08, "alpha3": -1.1920928955078125e-07, "beta0": 90112.0, "beta1": 16384.0, "beta2": -196608.0, "beta3": -65536.0}"#.as_bytes();

        let sbp_msg = {
            // JSON to SBP message from payload
            let mut iter = json2sbp_iter_msg(json_input);
            let from_payload = iter
                .next()
                .expect("no message found")
                .expect("failed to parse message");

            // JSON to SBP message from fields
            let mut iter = iter_messages_from_fields(json_input);
            let from_fields = iter
                .next()
                .expect("no message found")
                .expect("failed to parse message");

            assert_eq!(from_fields, from_payload);
            from_fields
        };
        match &sbp_msg {
            sbp::messages::Sbp::MsgGpsCnavMt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x98,
                    "Incorrect message type, expected 0x98, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.af0.almost_eq(5.00013906275853515e-04),
                    "incorrect value for af0, expected 5.00013906275853515e-04, is {:e}",
                    msg.af0
                );
                assert!(
                    msg.af1.almost_eq(-5.60262947146838997e-12),
                    "incorrect value for af1, expected -5.60262947146838997e-12, is {:e}",
                    msg.af1
                );
                assert!(
                    msg.af2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for af2, expected 0.00000000000000000e+00, is {:e}",
                    msg.af2
                );
                assert!(
                    msg.alpha0.almost_eq(1.11758708953857422e-08),
                    "incorrect value for alpha0, expected 1.11758708953857422e-08, is {:e}",
                    msg.alpha0
                );
                assert!(
                    msg.alpha1.almost_eq(7.45058059692382812e-09),
                    "incorrect value for alpha1, expected 7.45058059692382812e-09, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-5.96046447753906250e-08),
                    "incorrect value for alpha2, expected -5.96046447753906250e-08, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(-1.19209289550781250e-07),
                    "incorrect value for alpha3, expected -1.19209289550781250e-07, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.beta0.almost_eq(9.01120000000000000e+04),
                    "incorrect value for beta0, expected 9.01120000000000000e+04, is {:e}",
                    msg.beta0
                );
                assert!(
                    msg.beta1.almost_eq(1.63840000000000000e+04),
                    "incorrect value for beta1, expected 1.63840000000000000e+04, is {:e}",
                    msg.beta1
                );
                assert!(
                    msg.beta2.almost_eq(-1.96608000000000000e+05),
                    "incorrect value for beta2, expected -1.96608000000000000e+05, is {:e}",
                    msg.beta2
                );
                assert!(
                    msg.beta3.almost_eq(-6.55360000000000000e+04),
                    "incorrect value for beta3, expected -6.55360000000000000e+04, is {:e}",
                    msg.beta3
                );
                assert_eq!(
                    msg.flags, 0,
                    "incorrect value for flags, expected 0, is {}",
                    msg.flags
                );
                assert_eq!(
                    msg.gd_valid, 31,
                    "incorrect value for gd_valid, expected 31, is {}",
                    msg.gd_valid
                );
                assert!(
                    msg.isc_l1ca.almost_eq(7.85803422331809998e-10),
                    "incorrect value for isc_l1ca, expected 7.85803422331809998e-10, is {:e}",
                    msg.isc_l1ca
                );
                assert!(
                    msg.isc_l2c.almost_eq(-7.62520357966423035e-09),
                    "incorrect value for isc_l2c, expected -7.62520357966423035e-09, is {:e}",
                    msg.isc_l2c
                );
                assert!(
                    msg.isc_l5i5.almost_eq(-9.02218744158744812e-09),
                    "incorrect value for isc_l5i5, expected -9.02218744158744812e-09, is {:e}",
                    msg.isc_l5i5
                );
                assert!(
                    msg.isc_l5q5.almost_eq(-8.64383764564990997e-09),
                    "incorrect value for isc_l5q5, expected -8.64383764564990997e-09, is {:e}",
                    msg.isc_l5q5
                );
                assert_eq!(
                    msg.sid.code, 9,
                    "incorrect value for sid.code, expected 9, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 25,
                    "incorrect value for sid.sat, expected 25, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.t_msg.tow, 223206,
                    "incorrect value for t_msg.tow, expected 223206, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd.almost_eq(-1.16124283522367477e-08),
                    "incorrect value for tgd, expected -1.16124283522367477e-08, is {:e}",
                    msg.tgd
                );
                assert_eq!(
                    msg.toc.tow, 226800,
                    "incorrect value for toc.tow, expected 226800, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
                assert_eq!(
                    msg.top.tow, 212400,
                    "incorrect value for top.tow, expected 212400, is {}",
                    msg.top.tow
                );
                assert_eq!(
                    msg.top.wn, 2446,
                    "incorrect value for top.wn, expected 2446, is {}",
                    msg.top.wn
                );
                assert_eq!(
                    msg.ura_ned0, -3,
                    "incorrect value for ura_ned0, expected -3, is {}",
                    msg.ura_ned0
                );
                assert_eq!(
                    msg.ura_ned1, 1,
                    "incorrect value for ura_ned1, expected 1, is {}",
                    msg.ura_ned1
                );
                assert_eq!(
                    msg.ura_ned2, 2,
                    "incorrect value for ura_ned2, expected 2, is {}",
                    msg.ura_ned2
                );
            }
            _ => panic!("Invalid message type! Expected a MsgGPSCnavMt30"),
        };
    }
    {
        let json_input = r#"{"preamble": 85, "msg_type": 152, "sender": 61568, "length": 93, "payload": "BQHsZwMAjgkAsD0DAI4J/gAD8HUDAI4JAAAAwF/YIL8AQF8sAAAAAAAAg7EAABCwAADNsQAAAAAAAAAAHwAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDH", "crc": 28149, "sid": {"sat": 5, "code": 1}, "t_msg": {"tow": 223212, "wn": 2446}, "flags": 0, "top": {"tow": 212400, "wn": 2446}, "ura_ned0": -2, "ura_ned1": 0, "ura_ned2": 3, "toc": {"tow": 226800, "wn": 2446}, "af0": -0.00012851876090280712, "af1": 3.1725733151688473e-12, "af2": 0.0, "tgd": -3.812601789832115e-09, "isc_l1ca": -5.238689482212067e-10, "isc_l2c": -5.966285243630409e-09, "isc_l5i5": 0.0, "isc_l5q5": 0.0, "gd_valid": 31, "alpha0": 1.1175870895385742e-08, "alpha1": 7.450580596923828e-09, "alpha2": -5.960464477539063e-08, "alpha3": -1.1920928955078125e-07, "beta0": 90112.0, "beta1": 16384.0, "beta2": -196608.0, "beta3": -65536.0}"#.as_bytes();

        let sbp_msg = {
            // JSON to SBP message from payload
            let mut iter = json2sbp_iter_msg(json_input);
            let from_payload = iter
                .next()
                .expect("no message found")
                .expect("failed to parse message");

            // JSON to SBP message from fields
            let mut iter = iter_messages_from_fields(json_input);
            let from_fields = iter
                .next()
                .expect("no message found")
                .expect("failed to parse message");

            assert_eq!(from_fields, from_payload);
            from_fields
        };
        match &sbp_msg {
            sbp::messages::Sbp::MsgGpsCnavMt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x98,
                    "Incorrect message type, expected 0x98, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.af0.almost_eq(-1.28518760902807117e-04),
                    "incorrect value for af0, expected -1.28518760902807117e-04, is {:e}",
                    msg.af0
                );
                assert!(
                    msg.af1.almost_eq(3.17257331516884733e-12),
                    "incorrect value for af1, expected 3.17257331516884733e-12, is {:e}",
                    msg.af1
                );
                assert!(
                    msg.af2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for af2, expected 0.00000000000000000e+00, is {:e}",
                    msg.af2
                );
                assert!(
                    msg.alpha0.almost_eq(1.11758708953857422e-08),
                    "incorrect value for alpha0, expected 1.11758708953857422e-08, is {:e}",
                    msg.alpha0
                );
                assert!(
                    msg.alpha1.almost_eq(7.45058059692382812e-09),
                    "incorrect value for alpha1, expected 7.45058059692382812e-09, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-5.96046447753906250e-08),
                    "incorrect value for alpha2, expected -5.96046447753906250e-08, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(-1.19209289550781250e-07),
                    "incorrect value for alpha3, expected -1.19209289550781250e-07, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.beta0.almost_eq(9.01120000000000000e+04),
                    "incorrect value for beta0, expected 9.01120000000000000e+04, is {:e}",
                    msg.beta0
                );
                assert!(
                    msg.beta1.almost_eq(1.63840000000000000e+04),
                    "incorrect value for beta1, expected 1.63840000000000000e+04, is {:e}",
                    msg.beta1
                );
                assert!(
                    msg.beta2.almost_eq(-1.96608000000000000e+05),
                    "incorrect value for beta2, expected -1.96608000000000000e+05, is {:e}",
                    msg.beta2
                );
                assert!(
                    msg.beta3.almost_eq(-6.55360000000000000e+04),
                    "incorrect value for beta3, expected -6.55360000000000000e+04, is {:e}",
                    msg.beta3
                );
                assert_eq!(
                    msg.flags, 0,
                    "incorrect value for flags, expected 0, is {}",
                    msg.flags
                );
                assert_eq!(
                    msg.gd_valid, 31,
                    "incorrect value for gd_valid, expected 31, is {}",
                    msg.gd_valid
                );
                assert!(
                    msg.isc_l1ca.almost_eq(-5.23868948221206665e-10),
                    "incorrect value for isc_l1ca, expected -5.23868948221206665e-10, is {:e}",
                    msg.isc_l1ca
                );
                assert!(
                    msg.isc_l2c.almost_eq(-5.96628524363040924e-09),
                    "incorrect value for isc_l2c, expected -5.96628524363040924e-09, is {:e}",
                    msg.isc_l2c
                );
                assert!(
                    msg.isc_l5i5.almost_eq(0.00000000000000000e+00),
                    "incorrect value for isc_l5i5, expected 0.00000000000000000e+00, is {:e}",
                    msg.isc_l5i5
                );
                assert!(
                    msg.isc_l5q5.almost_eq(0.00000000000000000e+00),
                    "incorrect value for isc_l5q5, expected 0.00000000000000000e+00, is {:e}",
                    msg.isc_l5q5
                );
                assert_eq!(
                    msg.sid.code, 1,
                    "incorrect value for sid.code, expected 1, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 5,
                    "incorrect value for sid.sat, expected 5, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.t_msg.tow, 223212,
                    "incorrect value for t_msg.tow, expected 223212, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd.almost_eq(-3.81260178983211517e-09),
                    "incorrect value for tgd, expected -3.81260178983211517e-09, is {:e}",
                    msg.tgd
                );
                assert_eq!(
                    msg.toc.tow, 226800,
                    "incorrect value for toc.tow, expected 226800, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
                assert_eq!(
                    msg.top.tow, 212400,
                    "incorrect value for top.tow, expected 212400, is {}",
                    msg.top.tow
                );
                assert_eq!(
                    msg.top.wn, 2446,
                    "incorrect value for top.wn, expected 2446, is {}",
                    msg.top.wn
                );
                assert_eq!(
                    msg.ura_ned0, -2,
                    "incorrect value for ura_ned0, expected -2, is {}",
                    msg.ura_ned0
                );
                assert_eq!(
                    msg.ura_ned1, 0,
                    "incorrect value for ura_ned1, expected 0, is {}",
                    msg.ura_ned1
                );
                assert_eq!(
                    msg.ura_ned2, 3,
                    "incorrect value for ura_ned2, expected 3, is {}",
                    msg.ura_ned2
                );
            }
            _ => panic!("Invalid message type! Expected a MsgGPSCnavMt30"),
        };
    }
    {
        let json_input = r#"{"preamble": 85, "msg_type": 152, "sender": 61568, "length": 93, "payload": "DAH4ZwMAjgkAsD0DAI4J/AIB8HUDAI4JAAAAgFfMED8AAEmrAAAAAACADzIAAAAAAACeMQAAj7EAAJexHQAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDH", "crc": 50352, "sid": {"sat": 12, "code": 1}, "t_msg": {"tow": 223224, "wn": 2446}, "flags": 0, "top": {"tow": 212400, "wn": 2446}, "ura_ned0": -4, "ura_ned1": 2, "ura_ned2": 1, "toc": {"tow": 226800, "wn": 2446}, "af0": 6.408008630387485e-05, "af1": -7.140954494389007e-13, "af2": 0.0, "tgd": 8.352799341082573e-09, "isc_l1ca": 0.0, "isc_l2c": 4.598405212163925e-09, "isc_l5i5": -4.16184775531292e-09, "isc_l5q5": -4.394678398966789e-09, "gd_valid": 29, "alpha0": 1.1175870895385742e-08, "alpha1": 7.450580596923828e-09, "alpha2": -5.960464477539063e-08, "alpha3": -1.1920928955078125e-07, "beta0": 90112.0, "beta1": 16384.0, "beta2": -196608.0, "beta3": -65536.0}"#.as_bytes();

        let sbp_msg = {
            // JSON to SBP message from payload
            let mut iter = json2sbp_iter_msg(json_input);
            let from_payload = iter
                .next()
                .expect("no message found")
                .expect("failed to parse message");

            // JSON to SBP message from fields
            let mut iter = iter_messages_from_fields(json_input);
            let from_fields = iter
                .next()
                .expect("no message found")
                .expect("failed to parse message");

            assert_eq!(from_fields, from_payload);
            from_fields
        };
        match &sbp_msg {
            sbp::messages::Sbp::MsgGpsCnavMt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x98,
                    "Incorrect message type, expected 0x98, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.af0.almost_eq(6.40800863038748503e-05),
                    "incorrect value for af0, expected 6.40800863038748503e-05, is {:e}",
                    msg.af0
                );
                assert!(
                    msg.af1.almost_eq(-7.14095449438900687e-13),
                    "incorrect value for af1, expected -7.14095449438900687e-13, is {:e}",
                    msg.af1
                );
                assert!(
                    msg.af2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for af2, expected 0.00000000000000000e+00, is {:e}",
                    msg.af2
                );
                assert!(
                    msg.alpha0.almost_eq(1.11758708953857422e-08),
                    "incorrect value for alpha0, expected 1.11758708953857422e-08, is {:e}",
                    msg.alpha0
                );
                assert!(
                    msg.alpha1.almost_eq(7.45058059692382812e-09),
                    "incorrect value for alpha1, expected 7.45058059692382812e-09, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-5.96046447753906250e-08),
                    "incorrect value for alpha2, expected -5.96046447753906250e-08, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(-1.19209289550781250e-07),
                    "incorrect value for alpha3, expected -1.19209289550781250e-07, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.beta0.almost_eq(9.01120000000000000e+04),
                    "incorrect value for beta0, expected 9.01120000000000000e+04, is {:e}",
                    msg.beta0
                );
                assert!(
                    msg.beta1.almost_eq(1.63840000000000000e+04),
                    "incorrect value for beta1, expected 1.63840000000000000e+04, is {:e}",
                    msg.beta1
                );
                assert!(
                    msg.beta2.almost_eq(-1.96608000000000000e+05),
                    "incorrect value for beta2, expected -1.96608000000000000e+05, is {:e}",
                    msg.beta2
                );
                assert!(
                    msg.beta3.almost_eq(-6.55360000000000000e+04),
                    "incorrect value for beta3, expected -6.55360000000000000e+04, is {:e}",
                    msg.beta3
                );
                assert_eq!(
                    msg.flags, 0,
                    "incorrect value for flags, expected 0, is {}",
                    msg.flags
                );
                assert_eq!(
                    msg.gd_valid, 29,
                    "incorrect value for gd_valid, expected 29, is {}",
                    msg.gd_valid
                );
                assert!(
                    msg.isc_l1ca.almost_eq(0.00000000000000000e+00),
                    "incorrect value for isc_l1ca, expected 0.00000000000000000e+00, is {:e}",
                    msg.isc_l1ca
                );
                assert!(
                    msg.isc_l2c.almost_eq(4.59840521216392517e-09),
                    "incorrect value for isc_l2c, expected 4.59840521216392517e-09, is {:e}",
                    msg.isc_l2c
                );
                assert!(
                    msg.isc_l5i5.almost_eq(-4.16184775531291962e-09),
                    "incorrect value for isc_l5i5, expected -4.16184775531291962e-09, is {:e}",
                    msg.isc_l5i5
                );
                assert!(
                    msg.isc_l5q5.almost_eq(-4.39467839896678925e-09),
                    "incorrect value for isc_l5q5, expected -4.39467839896678925e-09, is {:e}",
                    msg.isc_l5q5
                );
                assert_eq!(
                    msg.sid.code, 1,
                    "incorrect value for sid.code, expected 1, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 12,
                    "incorrect value for sid.sat, expected 12, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.t_msg.tow, 223224,
                    "incorrect value for t_msg.tow, expected 223224, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd.almost_eq(8.35279934108257294e-09),
                    "incorrect value for tgd, expected 8.35279934108257294e-09, is {:e}",
                    msg.tgd
                );
                assert_eq!(
                    msg.toc.tow, 226800,
                    "incorrect value for toc.tow, expected 226800, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
                assert_eq!(
                    msg.top.tow, 212400,
                    "incorrect value for top.tow, expected 212400, is {}",
                    msg.top.tow
                );
                assert_eq!(
                    msg.top.wn, 2446,
                    "incorrect value for top.wn, expected 2446, is {}",
                    msg.top.wn
                );
                assert_eq!(
                    msg.ura_ned0, -4,
                    "incorrect value for ura_ned0, expected -4, is {}",
                    msg.ura_ned0
                );
                assert_eq!(
                    msg.ura_ned1, 2,
                    "incorrect value for ura_ned1, expected 2, is {}",
                    msg.ura_ned1
                );
                assert_eq!(
                    msg.ura_ned2, 1,
                    "incorrect value for ura_ned2, expected 1, is {}",
                    msg.ura_ned2
                );
            }
            _ => panic!("Invalid message type! Expected a MsgGPSCnavMt30"),
        };
    }
}

/// Tests [`sbp::json::JsonEncoder`] for roundtrip SBP message -> JSON
///
/// Assumes:
/// -   [`self::test_auto_check_sbp_observation_msg_gps_cnav_mt30`] passes
///
/// Asserts:
/// -   SBP fields equates to that of the field
/// -   Payload is identical
#[test]
#[cfg(feature = "json")]
fn test_sbp2json_auto_check_sbp_observation_msg_gps_cnav_mt30() {
    {
        let mut payload = Cursor::new(vec![
            85, 152, 0, 128, 240, 93, 25, 9, 230, 103, 3, 0, 142, 9, 0, 176, 61, 3, 0, 142, 9, 253,
            1, 2, 240, 117, 3, 0, 142, 9, 0, 0, 0, 176, 107, 98, 64, 63, 0, 32, 197, 172, 0, 0, 0,
            0, 0, 128, 71, 178, 0, 0, 88, 48, 0, 0, 3, 178, 0, 0, 27, 178, 0, 128, 20, 178, 31, 0,
            0, 64, 50, 0, 0, 0, 50, 0, 0, 128, 179, 0, 0, 0, 180, 0, 0, 176, 71, 0, 0, 128, 70, 0,
            0, 64, 200, 0, 0, 128, 199, 193, 30,
        ]);

        // Construct sbp message
        let sbp_msg = {
            let mut msgs = iter_messages(&mut payload);
            msgs.next()
                .expect("no message found")
                .expect("failed to parse message")
        };

        let mut json_buffer = vec![];
        // Populate json buffer, CompactFormatter
        sbp::json::JsonEncoder::new(&mut json_buffer, sbp::json::CompactFormatter {})
            .send(&sbp_msg)
            .unwrap();

        // Reconstruct Sbp message from json fields, roundtrip
        let sbp_msg = sbp::messages::Sbp::MsgGpsCnavMt30(
            serde_json::from_str(
                std::str::from_utf8(json_buffer.as_slice())
                    .unwrap()
                    .to_string()
                    .as_str(),
            )
            .unwrap(),
        );
        match &sbp_msg {
            sbp::messages::Sbp::MsgGpsCnavMt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x98,
                    "Incorrect message type, expected 0x98, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.af0.almost_eq(5.00013906275853515e-04),
                    "incorrect value for af0, expected 5.00013906275853515e-04, is {:e}",
                    msg.af0
                );
                assert!(
                    msg.af1.almost_eq(-5.60262947146838997e-12),
                    "incorrect value for af1, expected -5.60262947146838997e-12, is {:e}",
                    msg.af1
                );
                assert!(
                    msg.af2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for af2, expected 0.00000000000000000e+00, is {:e}",
                    msg.af2
                );
                assert!(
                    msg.alpha0.almost_eq(1.11758708953857422e-08),
                    "incorrect value for alpha0, expected 1.11758708953857422e-08, is {:e}",
                    msg.alpha0
                );
                assert!(
                    msg.alpha1.almost_eq(7.45058059692382812e-09),
                    "incorrect value for alpha1, expected 7.45058059692382812e-09, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-5.96046447753906250e-08),
                    "incorrect value for alpha2, expected -5.96046447753906250e-08, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(-1.19209289550781250e-07),
                    "incorrect value for alpha3, expected -1.19209289550781250e-07, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.beta0.almost_eq(9.01120000000000000e+04),
                    "incorrect value for beta0, expected 9.01120000000000000e+04, is {:e}",
                    msg.beta0
                );
                assert!(
                    msg.beta1.almost_eq(1.63840000000000000e+04),
                    "incorrect value for beta1, expected 1.63840000000000000e+04, is {:e}",
                    msg.beta1
                );
                assert!(
                    msg.beta2.almost_eq(-1.96608000000000000e+05),
                    "incorrect value for beta2, expected -1.96608000000000000e+05, is {:e}",
                    msg.beta2
                );
                assert!(
                    msg.beta3.almost_eq(-6.55360000000000000e+04),
                    "incorrect value for beta3, expected -6.55360000000000000e+04, is {:e}",
                    msg.beta3
                );
                assert_eq!(
                    msg.flags, 0,
                    "incorrect value for flags, expected 0, is {}",
                    msg.flags
                );
                assert_eq!(
                    msg.gd_valid, 31,
                    "incorrect value for gd_valid, expected 31, is {}",
                    msg.gd_valid
                );
                assert!(
                    msg.isc_l1ca.almost_eq(7.85803422331809998e-10),
                    "incorrect value for isc_l1ca, expected 7.85803422331809998e-10, is {:e}",
                    msg.isc_l1ca
                );
                assert!(
                    msg.isc_l2c.almost_eq(-7.62520357966423035e-09),
                    "incorrect value for isc_l2c, expected -7.62520357966423035e-09, is {:e}",
                    msg.isc_l2c
                );
                assert!(
                    msg.isc_l5i5.almost_eq(-9.02218744158744812e-09),
                    "incorrect value for isc_l5i5, expected -9.02218744158744812e-09, is {:e}",
                    msg.isc_l5i5
                );
                assert!(
                    msg.isc_l5q5.almost_eq(-8.64383764564990997e-09),
                    "incorrect value for isc_l5q5, expected -8.64383764564990997e-09, is {:e}",
                    msg.isc_l5q5
                );
                assert_eq!(
                    msg.sid.code, 9,
                    "incorrect value for sid.code, expected 9, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 25,
                    "incorrect value for sid.sat, expected 25, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.t_msg.tow, 223206,
                    "incorrect value for t_msg.tow, expected 223206, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd.almost_eq(-1.16124283522367477e-08),
                    "incorrect value for tgd, expected -1.16124283522367477e-08, is {:e}",
                    msg.tgd
                );
                assert_eq!(
                    msg.toc.tow, 226800,
                    "incorrect value for toc.tow, expected 226800, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
                assert_eq!(
                    msg.top.tow, 212400,
                    "incorrect value for top.tow, expected 212400, is {}",
                    msg.top.tow
                );
                assert_eq!(
                    msg.top.wn, 2446,
                    "incorrect value for top.wn, expected 2446, is {}",
                    msg.top.wn
                );
                assert_eq!(
                    msg.ura_ned0, -3,
                    "incorrect value for ura_ned0, expected -3, is {}",
                    msg.ura_ned0
                );
                assert_eq!(
                    msg.ura_ned1, 1,
                    "incorrect value for ura_ned1, expected 1, is {}",
                    msg.ura_ned1
                );
                assert_eq!(
                    msg.ura_ned2, 2,
                    "incorrect value for ura_ned2, expected 2, is {}",
                    msg.ura_ned2
                );
            }
            _ => panic!("Invalid message type! Expected a MsgGPSCnavMt30"),
        };

        // Check payload is still identical
        let frame = sbp::to_vec(&sbp_msg).unwrap();
        assert_eq!(frame, payload.into_inner());
    }
    {
        let mut payload = Cursor::new(vec![
            85, 152, 0, 128, 240, 93, 5, 1, 236, 103, 3, 0, 142, 9, 0, 176, 61, 3, 0, 142, 9, 254,
            0, 3, 240, 117, 3, 0, 142, 9, 0, 0, 0, 192, 95, 216, 32, 191, 0, 64, 95, 44, 0, 0, 0,
            0, 0, 0, 131, 177, 0, 0, 16, 176, 0, 0, 205, 177, 0, 0, 0, 0, 0, 0, 0, 0, 31, 0, 0, 64,
            50, 0, 0, 0, 50, 0, 0, 128, 179, 0, 0, 0, 180, 0, 0, 176, 71, 0, 0, 128, 70, 0, 0, 64,
            200, 0, 0, 128, 199, 245, 109,
        ]);

        // Construct sbp message
        let sbp_msg = {
            let mut msgs = iter_messages(&mut payload);
            msgs.next()
                .expect("no message found")
                .expect("failed to parse message")
        };

        let mut json_buffer = vec![];
        // Populate json buffer, CompactFormatter
        sbp::json::JsonEncoder::new(&mut json_buffer, sbp::json::CompactFormatter {})
            .send(&sbp_msg)
            .unwrap();

        // Reconstruct Sbp message from json fields, roundtrip
        let sbp_msg = sbp::messages::Sbp::MsgGpsCnavMt30(
            serde_json::from_str(
                std::str::from_utf8(json_buffer.as_slice())
                    .unwrap()
                    .to_string()
                    .as_str(),
            )
            .unwrap(),
        );
        match &sbp_msg {
            sbp::messages::Sbp::MsgGpsCnavMt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x98,
                    "Incorrect message type, expected 0x98, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.af0.almost_eq(-1.28518760902807117e-04),
                    "incorrect value for af0, expected -1.28518760902807117e-04, is {:e}",
                    msg.af0
                );
                assert!(
                    msg.af1.almost_eq(3.17257331516884733e-12),
                    "incorrect value for af1, expected 3.17257331516884733e-12, is {:e}",
                    msg.af1
                );
                assert!(
                    msg.af2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for af2, expected 0.00000000000000000e+00, is {:e}",
                    msg.af2
                );
                assert!(
                    msg.alpha0.almost_eq(1.11758708953857422e-08),
                    "incorrect value for alpha0, expected 1.11758708953857422e-08, is {:e}",
                    msg.alpha0
                );
                assert!(
                    msg.alpha1.almost_eq(7.45058059692382812e-09),
                    "incorrect value for alpha1, expected 7.45058059692382812e-09, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-5.96046447753906250e-08),
                    "incorrect value for alpha2, expected -5.96046447753906250e-08, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(-1.19209289550781250e-07),
                    "incorrect value for alpha3, expected -1.19209289550781250e-07, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.beta0.almost_eq(9.01120000000000000e+04),
                    "incorrect value for beta0, expected 9.01120000000000000e+04, is {:e}",
                    msg.beta0
                );
                assert!(
                    msg.beta1.almost_eq(1.63840000000000000e+04),
                    "incorrect value for beta1, expected 1.63840000000000000e+04, is {:e}",
                    msg.beta1
                );
                assert!(
                    msg.beta2.almost_eq(-1.96608000000000000e+05),
                    "incorrect value for beta2, expected -1.96608000000000000e+05, is {:e}",
                    msg.beta2
                );
                assert!(
                    msg.beta3.almost_eq(-6.55360000000000000e+04),
                    "incorrect value for beta3, expected -6.55360000000000000e+04, is {:e}",
                    msg.beta3
                );
                assert_eq!(
                    msg.flags, 0,
                    "incorrect value for flags, expected 0, is {}",
                    msg.flags
                );
                assert_eq!(
                    msg.gd_valid, 31,
                    "incorrect value for gd_valid, expected 31, is {}",
                    msg.gd_valid
                );
                assert!(
                    msg.isc_l1ca.almost_eq(-5.23868948221206665e-10),
                    "incorrect value for isc_l1ca, expected -5.23868948221206665e-10, is {:e}",
                    msg.isc_l1ca
                );
                assert!(
                    msg.isc_l2c.almost_eq(-5.96628524363040924e-09),
                    "incorrect value for isc_l2c, expected -5.96628524363040924e-09, is {:e}",
                    msg.isc_l2c
                );
                assert!(
                    msg.isc_l5i5.almost_eq(0.00000000000000000e+00),
                    "incorrect value for isc_l5i5, expected 0.00000000000000000e+00, is {:e}",
                    msg.isc_l5i5
                );
                assert!(
                    msg.isc_l5q5.almost_eq(0.00000000000000000e+00),
                    "incorrect value for isc_l5q5, expected 0.00000000000000000e+00, is {:e}",
                    msg.isc_l5q5
                );
                assert_eq!(
                    msg.sid.code, 1,
                    "incorrect value for sid.code, expected 1, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 5,
                    "incorrect value for sid.sat, expected 5, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.t_msg.tow, 223212,
                    "incorrect value for t_msg.tow, expected 223212, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd.almost_eq(-3.81260178983211517e-09),
                    "incorrect value for tgd, expected -3.81260178983211517e-09, is {:e}",
                    msg.tgd
                );
                assert_eq!(
                    msg.toc.tow, 226800,
                    "incorrect value for toc.tow, expected 226800, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
                assert_eq!(
                    msg.top.tow, 212400,
                    "incorrect value for top.tow, expected 212400, is {}",
                    msg.top.tow
                );
                assert_eq!(
                    msg.top.wn, 2446,
                    "incorrect value for top.wn, expected 2446, is {}",
                    msg.top.wn
                );
                assert_eq!(
                    msg.ura_ned0, -2,
                    "incorrect value for ura_ned0, expected -2, is {}",
                    msg.ura_ned0
                );
                assert_eq!(
                    msg.ura_ned1, 0,
                    "incorrect value for ura_ned1, expected 0, is {}",
                    msg.ura_ned1
                );
                assert_eq!(
                    msg.ura_ned2, 3,
                    "incorrect value for ura_ned2, expected 3, is {}",
                    msg.ura_ned2
                );
            }
            _ => panic!("Invalid message type! Expected a MsgGPSCnavMt30"),
        };

        // Check payload is still identical
        let frame = sbp::to_vec(&sbp_msg).unwrap();
        assert_eq!(frame, payload.into_inner());
    }
    {
        let mut payload = Cursor::new(vec![
            85, 152, 0, 128, 240, 93, 12, 1, 248, 103, 3, 0, 142, 9, 0, 176, 61, 3, 0, 142, 9, 252,
            2, 1, 240, 117, 3, 0, 142, 9, 0, 0, 0, 128, 87, 204, 16, 63, 0, 0, 73, 171, 0, 0, 0, 0,
            0, 128, 15, 50, 0, 0, 0, 0, 0, 0, 158, 49, 0, 0, 143, 177, 0, 0, 151, 177, 29, 0, 0,
            64, 50, 0, 0, 0, 50, 0, 0, 128, 179, 0, 0, 0, 180, 0, 0, 176, 71, 0, 0, 128, 70, 0, 0,
            64, 200, 0, 0, 128, 199, 176, 196,
        ]);

        // Construct sbp message
        let sbp_msg = {
            let mut msgs = iter_messages(&mut payload);
            msgs.next()
                .expect("no message found")
                .expect("failed to parse message")
        };

        let mut json_buffer = vec![];
        // Populate json buffer, CompactFormatter
        sbp::json::JsonEncoder::new(&mut json_buffer, sbp::json::CompactFormatter {})
            .send(&sbp_msg)
            .unwrap();

        // Reconstruct Sbp message from json fields, roundtrip
        let sbp_msg = sbp::messages::Sbp::MsgGpsCnavMt30(
            serde_json::from_str(
                std::str::from_utf8(json_buffer.as_slice())
                    .unwrap()
                    .to_string()
                    .as_str(),
            )
            .unwrap(),
        );
        match &sbp_msg {
            sbp::messages::Sbp::MsgGpsCnavMt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x98,
                    "Incorrect message type, expected 0x98, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.af0.almost_eq(6.40800863038748503e-05),
                    "incorrect value for af0, expected 6.40800863038748503e-05, is {:e}",
                    msg.af0
                );
                assert!(
                    msg.af1.almost_eq(-7.14095449438900687e-13),
                    "incorrect value for af1, expected -7.14095449438900687e-13, is {:e}",
                    msg.af1
                );
                assert!(
                    msg.af2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for af2, expected 0.00000000000000000e+00, is {:e}",
                    msg.af2
                );
                assert!(
                    msg.alpha0.almost_eq(1.11758708953857422e-08),
                    "incorrect value for alpha0, expected 1.11758708953857422e-08, is {:e}",
                    msg.alpha0
                );
                assert!(
                    msg.alpha1.almost_eq(7.45058059692382812e-09),
                    "incorrect value for alpha1, expected 7.45058059692382812e-09, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-5.96046447753906250e-08),
                    "incorrect value for alpha2, expected -5.96046447753906250e-08, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(-1.19209289550781250e-07),
                    "incorrect value for alpha3, expected -1.19209289550781250e-07, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.beta0.almost_eq(9.01120000000000000e+04),
                    "incorrect value for beta0, expected 9.01120000000000000e+04, is {:e}",
                    msg.beta0
                );
                assert!(
                    msg.beta1.almost_eq(1.63840000000000000e+04),
                    "incorrect value for beta1, expected 1.63840000000000000e+04, is {:e}",
                    msg.beta1
                );
                assert!(
                    msg.beta2.almost_eq(-1.96608000000000000e+05),
                    "incorrect value for beta2, expected -1.96608000000000000e+05, is {:e}",
                    msg.beta2
                );
                assert!(
                    msg.beta3.almost_eq(-6.55360000000000000e+04),
                    "incorrect value for beta3, expected -6.55360000000000000e+04, is {:e}",
                    msg.beta3
                );
                assert_eq!(
                    msg.flags, 0,
                    "incorrect value for flags, expected 0, is {}",
                    msg.flags
                );
                assert_eq!(
                    msg.gd_valid, 29,
                    "incorrect value for gd_valid, expected 29, is {}",
                    msg.gd_valid
                );
                assert!(
                    msg.isc_l1ca.almost_eq(0.00000000000000000e+00),
                    "incorrect value for isc_l1ca, expected 0.00000000000000000e+00, is {:e}",
                    msg.isc_l1ca
                );
                assert!(
                    msg.isc_l2c.almost_eq(4.59840521216392517e-09),
                    "incorrect value for isc_l2c, expected 4.59840521216392517e-09, is {:e}",
                    msg.isc_l2c
                );
                assert!(
                    msg.isc_l5i5.almost_eq(-4.16184775531291962e-09),
                    "incorrect value for isc_l5i5, expected -4.16184775531291962e-09, is {:e}",
                    msg.isc_l5i5
                );
                assert!(
                    msg.isc_l5q5.almost_eq(-4.39467839896678925e-09),
                    "incorrect value for isc_l5q5, expected -4.39467839896678925e-09, is {:e}",
                    msg.isc_l5q5
                );
                assert_eq!(
                    msg.sid.code, 1,
                    "incorrect value for sid.code, expected 1, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 12,
                    "incorrect value for sid.sat, expected 12, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.t_msg.tow, 223224,
                    "incorrect value for t_msg.tow, expected 223224, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd.almost_eq(8.35279934108257294e-09),
                    "incorrect value for tgd, expected 8.35279934108257294e-09, is {:e}",
                    msg.tgd
                );
                assert_eq!(
                    msg.toc.tow, 226800,
                    "incorrect value for toc.tow, expected 226800, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
                assert_eq!(
                    msg.top.tow, 212400,
                    "incorrect value for top.tow, expected 212400, is {}",
                    msg.top.tow
                );
                assert_eq!(
                    msg.top.wn, 2446,
                    "incorrect value for top.wn, expected 2446, is {}",
                    msg.top.wn
                );
                assert_eq!(
                    msg.ura_ned0, -4,
                    "incorrect value for ura_ned0, expected -4, is {}",
                    msg.ura_ned0
                );
                assert_eq!(
                    msg.ura_ned1, 2,
                    "incorrect value for ura_ned1, expected 2, is {}",
                    msg.ura_ned1
                );
                assert_eq!(
                    msg.ura_ned2, 1,
                    "incorrect value for ura_ned2, expected 1, is {}",
                    msg.ura_ned2
                );
            }
            _ => panic!("Invalid message type! Expected a MsgGPSCnavMt30"),
        };

        // Check payload is still identical
        let frame = sbp::to_vec(&sbp_msg).unwrap();
        assert_eq!(frame, payload.into_inner());
    }
}
