/* Copyright (C) 2015-2022 Swift Navigation Inc.
 * Contact: https://support.swiftnav.com
 *
 * This source is subject to the license found in the file 'LICENSE' which must
 * be distributed together with this source. All other rights reserved.
 *
 * THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
 * EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
 * WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.
 */
package com.swiftnav.sbp.test;

// This file was auto-generated from
// spec/tests/yaml/swiftnav/sbp/observation/test_MsgBdsBcnav2Mt30.yaml by generate.py. Do not modify
// by hand!


import com.swiftnav.sbp.SBPMessage;
import com.swiftnav.sbp.observation.MsgBdsBcnav2Mt30;
import java.math.BigInteger;
import org.json.JSONObject;
import org.junit.Test;

public class auto_check_sbp_observation_MsgBdsBcnav2Mt30Test {

    public static boolean debug = false;
    private static final double DELTA = 1e-15;

    @Test
    public void test1() throws Throwable {
        if (debug)
            System.out.format("%n%s%n", "auto_check_sbp_observation_MsgBdsBcnav2Mt30Test.test1");
        byte[] payload =
                new byte[] {
                    (byte) 30, (byte) 47, (byte) 241, (byte) 103, (byte) 3, (byte) 0, (byte) 142,
                    (byte) 9, (byte) 0, (byte) 0, (byte) 2, (byte) 238, (byte) 103, (byte) 3,
                    (byte) 0, (byte) 142, (byte) 9, (byte) 189, (byte) 55, (byte) 6, (byte) 186,
                    (byte) 0, (byte) 236, (byte) 47, (byte) 45, (byte) 0, (byte) 0, (byte) 0,
                    (byte) 0, (byte) 105, (byte) 1, (byte) 0, (byte) 0, (byte) 83, (byte) 178,
                    (byte) 0, (byte) 0, (byte) 52, (byte) 177, (byte) 0, (byte) 0, (byte) 202,
                    (byte) 49, (byte) 7, (byte) 0, (byte) 0, (byte) 205, (byte) 65, (byte) 0,
                    (byte) 0, (byte) 24, (byte) 192, (byte) 0, (byte) 0, (byte) 144, (byte) 64,
                    (byte) 0, (byte) 0, (byte) 72, (byte) 64, (byte) 0, (byte) 0, (byte) 200,
                    (byte) 192, (byte) 0, (byte) 0, (byte) 160, (byte) 63, (byte) 0, (byte) 0,
                    (byte) 96, (byte) 191, (byte) 0, (byte) 0, (byte) 0, (byte) 63, (byte) 0,
                    (byte) 0, (byte) 208, (byte) 191,
                };
        SBPMessage sbp = new SBPMessage(0xF080, 0x9A, payload);
        MsgBdsBcnav2Mt30 msg = new MsgBdsBcnav2Mt30(sbp);
        JSONObject json = msg.toJSON();
        Number value;
        Number expected;
        org.junit.Assert.assertEquals(msg.a0, -5.11999998707324266e-04, DELTA);
        org.junit.Assert.assertEquals(msg.a1, 1.00000008274037100e-11, DELTA);
        org.junit.Assert.assertEquals(msg.a2, 0.00000000000000000e+00, DELTA);
        org.junit.Assert.assertEquals(msg.alpha1, 2.56250000000000000e+01, DELTA);
        org.junit.Assert.assertEquals(msg.alpha2, -2.37500000000000000e+00, DELTA);
        org.junit.Assert.assertEquals(msg.alpha3, 4.50000000000000000e+00, DELTA);
        org.junit.Assert.assertEquals(msg.alpha4, 3.12500000000000000e+00, DELTA);
        org.junit.Assert.assertEquals(msg.alpha5, -6.25000000000000000e+00, DELTA);
        org.junit.Assert.assertEquals(msg.alpha6, 1.25000000000000000e+00, DELTA);
        org.junit.Assert.assertEquals(msg.alpha7, -8.75000000000000000e-01, DELTA);
        org.junit.Assert.assertEquals(msg.alpha8, 5.00000000000000000e-01, DELTA);
        org.junit.Assert.assertEquals(msg.alpha9, -1.62500000000000000e+00, DELTA);
        value = msg.gd_valid;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.gd_valid + "' != '" + 7 + "'", value.equals(BigInteger.valueOf(7L)));
        } else {
            value = value.longValue();
            expected = 7L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.health;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.health + "' != '" + 0 + "'", value.equals(BigInteger.valueOf(0L)));
        } else {
            value = value.longValue();
            expected = 0L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.integrity;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.integrity + "' != '" + 0 + "'", value.equals(BigInteger.valueOf(0L)));
        } else {
            value = value.longValue();
            expected = 0L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.iodc;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.iodc + "' != '" + 361 + "'", value.equals(BigInteger.valueOf(361L)));
        } else {
            value = value.longValue();
            expected = 361L;
            org.junit.Assert.assertEquals(value, expected);
        }
        org.junit.Assert.assertEquals(msg.isc_b2ad, -2.61934474110603333e-09, DELTA);
        value = msg.sid.code;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.sid.code + "' != '" + 47 + "'",
                    value.equals(BigInteger.valueOf(47L)));
        } else {
            value = value.longValue();
            expected = 47L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.sid.sat;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.sid.sat + "' != '" + 30 + "'", value.equals(BigInteger.valueOf(30L)));
        } else {
            value = value.longValue();
            expected = 30L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.sismai;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.sismai + "' != '" + 2 + "'", value.equals(BigInteger.valueOf(2L)));
        } else {
            value = value.longValue();
            expected = 2L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.t_msg.tow;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.t_msg.tow + "' != '" + 223217 + "'",
                    value.equals(BigInteger.valueOf(223217L)));
        } else {
            value = value.longValue();
            expected = 223217L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.t_msg.wn;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.t_msg.wn + "' != '" + 2446 + "'",
                    value.equals(BigInteger.valueOf(2446L)));
        } else {
            value = value.longValue();
            expected = 2446L;
            org.junit.Assert.assertEquals(value, expected);
        }
        org.junit.Assert.assertEquals(msg.tgd_b1cp, 5.87897375226020813e-09, DELTA);
        org.junit.Assert.assertEquals(msg.tgd_b2ap, -1.22818164527416229e-08, DELTA);
        value = msg.toc.tow;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.toc.tow + "' != '" + 223214 + "'",
                    value.equals(BigInteger.valueOf(223214L)));
        } else {
            value = value.longValue();
            expected = 223214L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.toc.wn;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.toc.wn + "' != '" + 2446 + "'",
                    value.equals(BigInteger.valueOf(2446L)));
        } else {
            value = value.longValue();
            expected = 2446L;
            org.junit.Assert.assertEquals(value, expected);
        }

        org.junit.Assert.assertNotEquals("", msg.getFriendlyName());
    }
}
