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

// This file was auto-generated from spec/tests/yaml/swiftnav/sbp/observation/test_MsgBdsBcnav2Mt30.yaml by generate.py. Do not modify by hand!

use crate::*;

/// Tests [`sbp::iter_messages`], from payload into SBP messages
///
/// Asserts:
/// -   SBP fields equates to that of the field
/// -   Payload is identical
#[test]
fn test_auto_check_sbp_observation_msg_bds_bcnav2_mt30() {
    {
        let mut payload = Cursor::new(vec![
            85, 154, 0, 128, 240, 80, 30, 47, 241, 103, 3, 0, 142, 9, 0, 0, 2, 238, 103, 3, 0, 142,
            9, 189, 55, 6, 186, 0, 236, 47, 45, 0, 0, 0, 0, 105, 1, 0, 0, 83, 178, 0, 0, 52, 177,
            0, 0, 202, 49, 7, 0, 0, 205, 65, 0, 0, 24, 192, 0, 0, 144, 64, 0, 0, 72, 64, 0, 0, 200,
            192, 0, 0, 160, 63, 0, 0, 96, 191, 0, 0, 0, 63, 0, 0, 208, 191, 61, 202,
        ]);

        // Test the round trip payload parsing
        let sbp_msg = {
            let mut msgs = iter_messages(&mut payload);
            msgs.next()
                .expect("no message found")
                .expect("failed to parse message")
        };
        match &sbp_msg {
            sbp::messages::Sbp::MsgBdsBcnav2Mt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x9A,
                    "Incorrect message type, expected 0x9A, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.a0.almost_eq(-5.11999998707324266e-04),
                    "incorrect value for a0, expected -5.11999998707324266e-04, is {:e}",
                    msg.a0
                );
                assert!(
                    msg.a1.almost_eq(1.00000008274037100e-11),
                    "incorrect value for a1, expected 1.00000008274037100e-11, is {:e}",
                    msg.a1
                );
                assert!(
                    msg.a2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for a2, expected 0.00000000000000000e+00, is {:e}",
                    msg.a2
                );
                assert!(
                    msg.alpha1.almost_eq(2.56250000000000000e+01),
                    "incorrect value for alpha1, expected 2.56250000000000000e+01, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-2.37500000000000000e+00),
                    "incorrect value for alpha2, expected -2.37500000000000000e+00, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(4.50000000000000000e+00),
                    "incorrect value for alpha3, expected 4.50000000000000000e+00, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.alpha4.almost_eq(3.12500000000000000e+00),
                    "incorrect value for alpha4, expected 3.12500000000000000e+00, is {:e}",
                    msg.alpha4
                );
                assert!(
                    msg.alpha5.almost_eq(-6.25000000000000000e+00),
                    "incorrect value for alpha5, expected -6.25000000000000000e+00, is {:e}",
                    msg.alpha5
                );
                assert!(
                    msg.alpha6.almost_eq(1.25000000000000000e+00),
                    "incorrect value for alpha6, expected 1.25000000000000000e+00, is {:e}",
                    msg.alpha6
                );
                assert!(
                    msg.alpha7.almost_eq(-8.75000000000000000e-01),
                    "incorrect value for alpha7, expected -8.75000000000000000e-01, is {:e}",
                    msg.alpha7
                );
                assert!(
                    msg.alpha8.almost_eq(5.00000000000000000e-01),
                    "incorrect value for alpha8, expected 5.00000000000000000e-01, is {:e}",
                    msg.alpha8
                );
                assert!(
                    msg.alpha9.almost_eq(-1.62500000000000000e+00),
                    "incorrect value for alpha9, expected -1.62500000000000000e+00, is {:e}",
                    msg.alpha9
                );
                assert_eq!(
                    msg.gd_valid, 7,
                    "incorrect value for gd_valid, expected 7, is {}",
                    msg.gd_valid
                );
                assert_eq!(
                    msg.health, 0,
                    "incorrect value for health, expected 0, is {}",
                    msg.health
                );
                assert_eq!(
                    msg.integrity, 0,
                    "incorrect value for integrity, expected 0, is {}",
                    msg.integrity
                );
                assert_eq!(
                    msg.iodc, 361,
                    "incorrect value for iodc, expected 361, is {}",
                    msg.iodc
                );
                assert!(
                    msg.isc_b2ad.almost_eq(-2.61934474110603333e-09),
                    "incorrect value for isc_b2ad, expected -2.61934474110603333e-09, is {:e}",
                    msg.isc_b2ad
                );
                assert_eq!(
                    msg.sid.code, 47,
                    "incorrect value for sid.code, expected 47, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 30,
                    "incorrect value for sid.sat, expected 30, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.sismai, 2,
                    "incorrect value for sismai, expected 2, is {}",
                    msg.sismai
                );
                assert_eq!(
                    msg.t_msg.tow, 223217,
                    "incorrect value for t_msg.tow, expected 223217, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd_b1cp.almost_eq(5.87897375226020813e-09),
                    "incorrect value for tgd_b1cp, expected 5.87897375226020813e-09, is {:e}",
                    msg.tgd_b1cp
                );
                assert!(
                    msg.tgd_b2ap.almost_eq(-1.22818164527416229e-08),
                    "incorrect value for tgd_b2ap, expected -1.22818164527416229e-08, is {:e}",
                    msg.tgd_b2ap
                );
                assert_eq!(
                    msg.toc.tow, 223214,
                    "incorrect value for toc.tow, expected 223214, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
            }
            _ => panic!("Invalid message type! Expected a MsgBdsBcnav2Mt30"),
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
fn test_json2sbp_auto_check_sbp_observation_msg_bds_bcnav2_mt30() {
    {
        let json_input = r#"{"preamble": 85, "msg_type": 154, "sender": 61568, "length": 80, "payload": "Hi/xZwMAjgkAAALuZwMAjgm9Nwa6AOwvLQAAAABpAQAAU7IAADSxAADKMQcAAM1BAAAYwAAAkEAAAEhAAADIwAAAoD8AAGC/AAAAPwAA0L8=", "crc": 51773, "sid": {"sat": 30, "code": 47}, "t_msg": {"tow": 223217, "wn": 2446}, "health": 0, "integrity": 0, "sismai": 2, "toc": {"tow": 223214, "wn": 2446}, "a0": -0.0005119999987073243, "a1": 1.000000082740371e-11, "a2": 0.0, "iodc": 361, "tgd_b2ap": -1.2281816452741623e-08, "isc_b2ad": -2.6193447411060333e-09, "tgd_b1cp": 5.878973752260208e-09, "gd_valid": 7, "alpha1": 25.625, "alpha2": -2.375, "alpha3": 4.5, "alpha4": 3.125, "alpha5": -6.25, "alpha6": 1.25, "alpha7": -0.875, "alpha8": 0.5, "alpha9": -1.625}"#.as_bytes();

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
            sbp::messages::Sbp::MsgBdsBcnav2Mt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x9A,
                    "Incorrect message type, expected 0x9A, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.a0.almost_eq(-5.11999998707324266e-04),
                    "incorrect value for a0, expected -5.11999998707324266e-04, is {:e}",
                    msg.a0
                );
                assert!(
                    msg.a1.almost_eq(1.00000008274037100e-11),
                    "incorrect value for a1, expected 1.00000008274037100e-11, is {:e}",
                    msg.a1
                );
                assert!(
                    msg.a2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for a2, expected 0.00000000000000000e+00, is {:e}",
                    msg.a2
                );
                assert!(
                    msg.alpha1.almost_eq(2.56250000000000000e+01),
                    "incorrect value for alpha1, expected 2.56250000000000000e+01, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-2.37500000000000000e+00),
                    "incorrect value for alpha2, expected -2.37500000000000000e+00, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(4.50000000000000000e+00),
                    "incorrect value for alpha3, expected 4.50000000000000000e+00, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.alpha4.almost_eq(3.12500000000000000e+00),
                    "incorrect value for alpha4, expected 3.12500000000000000e+00, is {:e}",
                    msg.alpha4
                );
                assert!(
                    msg.alpha5.almost_eq(-6.25000000000000000e+00),
                    "incorrect value for alpha5, expected -6.25000000000000000e+00, is {:e}",
                    msg.alpha5
                );
                assert!(
                    msg.alpha6.almost_eq(1.25000000000000000e+00),
                    "incorrect value for alpha6, expected 1.25000000000000000e+00, is {:e}",
                    msg.alpha6
                );
                assert!(
                    msg.alpha7.almost_eq(-8.75000000000000000e-01),
                    "incorrect value for alpha7, expected -8.75000000000000000e-01, is {:e}",
                    msg.alpha7
                );
                assert!(
                    msg.alpha8.almost_eq(5.00000000000000000e-01),
                    "incorrect value for alpha8, expected 5.00000000000000000e-01, is {:e}",
                    msg.alpha8
                );
                assert!(
                    msg.alpha9.almost_eq(-1.62500000000000000e+00),
                    "incorrect value for alpha9, expected -1.62500000000000000e+00, is {:e}",
                    msg.alpha9
                );
                assert_eq!(
                    msg.gd_valid, 7,
                    "incorrect value for gd_valid, expected 7, is {}",
                    msg.gd_valid
                );
                assert_eq!(
                    msg.health, 0,
                    "incorrect value for health, expected 0, is {}",
                    msg.health
                );
                assert_eq!(
                    msg.integrity, 0,
                    "incorrect value for integrity, expected 0, is {}",
                    msg.integrity
                );
                assert_eq!(
                    msg.iodc, 361,
                    "incorrect value for iodc, expected 361, is {}",
                    msg.iodc
                );
                assert!(
                    msg.isc_b2ad.almost_eq(-2.61934474110603333e-09),
                    "incorrect value for isc_b2ad, expected -2.61934474110603333e-09, is {:e}",
                    msg.isc_b2ad
                );
                assert_eq!(
                    msg.sid.code, 47,
                    "incorrect value for sid.code, expected 47, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 30,
                    "incorrect value for sid.sat, expected 30, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.sismai, 2,
                    "incorrect value for sismai, expected 2, is {}",
                    msg.sismai
                );
                assert_eq!(
                    msg.t_msg.tow, 223217,
                    "incorrect value for t_msg.tow, expected 223217, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd_b1cp.almost_eq(5.87897375226020813e-09),
                    "incorrect value for tgd_b1cp, expected 5.87897375226020813e-09, is {:e}",
                    msg.tgd_b1cp
                );
                assert!(
                    msg.tgd_b2ap.almost_eq(-1.22818164527416229e-08),
                    "incorrect value for tgd_b2ap, expected -1.22818164527416229e-08, is {:e}",
                    msg.tgd_b2ap
                );
                assert_eq!(
                    msg.toc.tow, 223214,
                    "incorrect value for toc.tow, expected 223214, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
            }
            _ => panic!("Invalid message type! Expected a MsgBdsBcnav2Mt30"),
        };
    }
}

/// Tests [`sbp::json::JsonEncoder`] for roundtrip SBP message -> JSON
///
/// Assumes:
/// -   [`self::test_auto_check_sbp_observation_msg_bds_bcnav2_mt30`] passes
///
/// Asserts:
/// -   SBP fields equates to that of the field
/// -   Payload is identical
#[test]
#[cfg(feature = "json")]
fn test_sbp2json_auto_check_sbp_observation_msg_bds_bcnav2_mt30() {
    {
        let mut payload = Cursor::new(vec![
            85, 154, 0, 128, 240, 80, 30, 47, 241, 103, 3, 0, 142, 9, 0, 0, 2, 238, 103, 3, 0, 142,
            9, 189, 55, 6, 186, 0, 236, 47, 45, 0, 0, 0, 0, 105, 1, 0, 0, 83, 178, 0, 0, 52, 177,
            0, 0, 202, 49, 7, 0, 0, 205, 65, 0, 0, 24, 192, 0, 0, 144, 64, 0, 0, 72, 64, 0, 0, 200,
            192, 0, 0, 160, 63, 0, 0, 96, 191, 0, 0, 0, 63, 0, 0, 208, 191, 61, 202,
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
        let sbp_msg = sbp::messages::Sbp::MsgBdsBcnav2Mt30(
            serde_json::from_str(
                std::str::from_utf8(json_buffer.as_slice())
                    .unwrap()
                    .to_string()
                    .as_str(),
            )
            .unwrap(),
        );
        match &sbp_msg {
            sbp::messages::Sbp::MsgBdsBcnav2Mt30(msg) => {
                let msg_type = msg.message_type().unwrap();
                assert_eq!(
                    msg_type, 0x9A,
                    "Incorrect message type, expected 0x9A, is {msg_type}"
                );
                let sender_id = msg.sender_id().unwrap();
                assert_eq!(
                    sender_id, 0xF080,
                    "incorrect sender id, expected 0xF080, is {sender_id}"
                );
                assert!(
                    msg.a0.almost_eq(-5.11999998707324266e-04),
                    "incorrect value for a0, expected -5.11999998707324266e-04, is {:e}",
                    msg.a0
                );
                assert!(
                    msg.a1.almost_eq(1.00000008274037100e-11),
                    "incorrect value for a1, expected 1.00000008274037100e-11, is {:e}",
                    msg.a1
                );
                assert!(
                    msg.a2.almost_eq(0.00000000000000000e+00),
                    "incorrect value for a2, expected 0.00000000000000000e+00, is {:e}",
                    msg.a2
                );
                assert!(
                    msg.alpha1.almost_eq(2.56250000000000000e+01),
                    "incorrect value for alpha1, expected 2.56250000000000000e+01, is {:e}",
                    msg.alpha1
                );
                assert!(
                    msg.alpha2.almost_eq(-2.37500000000000000e+00),
                    "incorrect value for alpha2, expected -2.37500000000000000e+00, is {:e}",
                    msg.alpha2
                );
                assert!(
                    msg.alpha3.almost_eq(4.50000000000000000e+00),
                    "incorrect value for alpha3, expected 4.50000000000000000e+00, is {:e}",
                    msg.alpha3
                );
                assert!(
                    msg.alpha4.almost_eq(3.12500000000000000e+00),
                    "incorrect value for alpha4, expected 3.12500000000000000e+00, is {:e}",
                    msg.alpha4
                );
                assert!(
                    msg.alpha5.almost_eq(-6.25000000000000000e+00),
                    "incorrect value for alpha5, expected -6.25000000000000000e+00, is {:e}",
                    msg.alpha5
                );
                assert!(
                    msg.alpha6.almost_eq(1.25000000000000000e+00),
                    "incorrect value for alpha6, expected 1.25000000000000000e+00, is {:e}",
                    msg.alpha6
                );
                assert!(
                    msg.alpha7.almost_eq(-8.75000000000000000e-01),
                    "incorrect value for alpha7, expected -8.75000000000000000e-01, is {:e}",
                    msg.alpha7
                );
                assert!(
                    msg.alpha8.almost_eq(5.00000000000000000e-01),
                    "incorrect value for alpha8, expected 5.00000000000000000e-01, is {:e}",
                    msg.alpha8
                );
                assert!(
                    msg.alpha9.almost_eq(-1.62500000000000000e+00),
                    "incorrect value for alpha9, expected -1.62500000000000000e+00, is {:e}",
                    msg.alpha9
                );
                assert_eq!(
                    msg.gd_valid, 7,
                    "incorrect value for gd_valid, expected 7, is {}",
                    msg.gd_valid
                );
                assert_eq!(
                    msg.health, 0,
                    "incorrect value for health, expected 0, is {}",
                    msg.health
                );
                assert_eq!(
                    msg.integrity, 0,
                    "incorrect value for integrity, expected 0, is {}",
                    msg.integrity
                );
                assert_eq!(
                    msg.iodc, 361,
                    "incorrect value for iodc, expected 361, is {}",
                    msg.iodc
                );
                assert!(
                    msg.isc_b2ad.almost_eq(-2.61934474110603333e-09),
                    "incorrect value for isc_b2ad, expected -2.61934474110603333e-09, is {:e}",
                    msg.isc_b2ad
                );
                assert_eq!(
                    msg.sid.code, 47,
                    "incorrect value for sid.code, expected 47, is {}",
                    msg.sid.code
                );
                assert_eq!(
                    msg.sid.sat, 30,
                    "incorrect value for sid.sat, expected 30, is {}",
                    msg.sid.sat
                );
                assert_eq!(
                    msg.sismai, 2,
                    "incorrect value for sismai, expected 2, is {}",
                    msg.sismai
                );
                assert_eq!(
                    msg.t_msg.tow, 223217,
                    "incorrect value for t_msg.tow, expected 223217, is {}",
                    msg.t_msg.tow
                );
                assert_eq!(
                    msg.t_msg.wn, 2446,
                    "incorrect value for t_msg.wn, expected 2446, is {}",
                    msg.t_msg.wn
                );
                assert!(
                    msg.tgd_b1cp.almost_eq(5.87897375226020813e-09),
                    "incorrect value for tgd_b1cp, expected 5.87897375226020813e-09, is {:e}",
                    msg.tgd_b1cp
                );
                assert!(
                    msg.tgd_b2ap.almost_eq(-1.22818164527416229e-08),
                    "incorrect value for tgd_b2ap, expected -1.22818164527416229e-08, is {:e}",
                    msg.tgd_b2ap
                );
                assert_eq!(
                    msg.toc.tow, 223214,
                    "incorrect value for toc.tow, expected 223214, is {}",
                    msg.toc.tow
                );
                assert_eq!(
                    msg.toc.wn, 2446,
                    "incorrect value for toc.wn, expected 2446, is {}",
                    msg.toc.wn
                );
            }
            _ => panic!("Invalid message type! Expected a MsgBdsBcnav2Mt30"),
        };

        // Check payload is still identical
        let frame = sbp::to_vec(&sbp_msg).unwrap();
        assert_eq!(frame, payload.into_inner());
    }
}
