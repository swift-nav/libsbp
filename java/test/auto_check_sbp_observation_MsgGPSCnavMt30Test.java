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
// spec/tests/yaml/swiftnav/sbp/observation/test_MsgGPSCnavMt30.yaml by generate.py. Do not modify
// by hand!


import com.swiftnav.sbp.SBPMessage;
import com.swiftnav.sbp.observation.MsgGPSCnavMt30;
import java.math.BigInteger;
import org.json.JSONObject;
import org.junit.Test;

public class auto_check_sbp_observation_MsgGPSCnavMt30Test {

    public static boolean debug = false;
    private static final double DELTA = 1e-15;

    @Test
    public void test1() throws Throwable {
        if (debug)
            System.out.format("%n%s%n", "auto_check_sbp_observation_MsgGPSCnavMt30Test.test1");
        byte[] payload =
                new byte[] {
                    (byte) 25, (byte) 9, (byte) 230, (byte) 103, (byte) 3, (byte) 0, (byte) 142,
                    (byte) 9, (byte) 0, (byte) 176, (byte) 61, (byte) 3, (byte) 0, (byte) 142,
                    (byte) 9, (byte) 253, (byte) 1, (byte) 2, (byte) 240, (byte) 117, (byte) 3,
                    (byte) 0, (byte) 142, (byte) 9, (byte) 0, (byte) 0, (byte) 0, (byte) 176,
                    (byte) 107, (byte) 98, (byte) 64, (byte) 63, (byte) 0, (byte) 32, (byte) 197,
                    (byte) 172, (byte) 0, (byte) 0, (byte) 0, (byte) 0, (byte) 0, (byte) 128,
                    (byte) 71, (byte) 178, (byte) 0, (byte) 0, (byte) 88, (byte) 48, (byte) 0,
                    (byte) 0, (byte) 3, (byte) 178, (byte) 0, (byte) 0, (byte) 27, (byte) 178,
                    (byte) 0, (byte) 128, (byte) 20, (byte) 178, (byte) 31, (byte) 0, (byte) 0,
                    (byte) 64, (byte) 50, (byte) 0, (byte) 0, (byte) 0, (byte) 50, (byte) 0,
                    (byte) 0, (byte) 128, (byte) 179, (byte) 0, (byte) 0, (byte) 0, (byte) 180,
                    (byte) 0, (byte) 0, (byte) 176, (byte) 71, (byte) 0, (byte) 0, (byte) 128,
                    (byte) 70, (byte) 0, (byte) 0, (byte) 64, (byte) 200, (byte) 0, (byte) 0,
                    (byte) 128, (byte) 199,
                };
        SBPMessage sbp = new SBPMessage(0xF080, 0x98, payload);
        MsgGPSCnavMt30 msg = new MsgGPSCnavMt30(sbp);
        JSONObject json = msg.toJSON();
        Number value;
        Number expected;
        org.junit.Assert.assertEquals(msg.af0, 5.00013906275853515e-04, DELTA);
        org.junit.Assert.assertEquals(msg.af1, -5.60262947146838997e-12, DELTA);
        org.junit.Assert.assertEquals(msg.af2, 0.00000000000000000e+00, DELTA);
        org.junit.Assert.assertEquals(msg.alpha0, 1.11758708953857422e-08, DELTA);
        org.junit.Assert.assertEquals(msg.alpha1, 7.45058059692382812e-09, DELTA);
        org.junit.Assert.assertEquals(msg.alpha2, -5.96046447753906250e-08, DELTA);
        org.junit.Assert.assertEquals(msg.alpha3, -1.19209289550781250e-07, DELTA);
        org.junit.Assert.assertEquals(msg.beta0, 9.01120000000000000e+04, DELTA);
        org.junit.Assert.assertEquals(msg.beta1, 1.63840000000000000e+04, DELTA);
        org.junit.Assert.assertEquals(msg.beta2, -1.96608000000000000e+05, DELTA);
        org.junit.Assert.assertEquals(msg.beta3, -6.55360000000000000e+04, DELTA);
        value = msg.flags;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.flags + "' != '" + 0 + "'", value.equals(BigInteger.valueOf(0L)));
        } else {
            value = value.longValue();
            expected = 0L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.gd_valid;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.gd_valid + "' != '" + 31 + "'",
                    value.equals(BigInteger.valueOf(31L)));
        } else {
            value = value.longValue();
            expected = 31L;
            org.junit.Assert.assertEquals(value, expected);
        }
        org.junit.Assert.assertEquals(msg.isc_l1ca, 7.85803422331809998e-10, DELTA);
        org.junit.Assert.assertEquals(msg.isc_l2c, -7.62520357966423035e-09, DELTA);
        org.junit.Assert.assertEquals(msg.isc_l5i5, -9.02218744158744812e-09, DELTA);
        org.junit.Assert.assertEquals(msg.isc_l5q5, -8.64383764564990997e-09, DELTA);
        value = msg.sid.code;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.sid.code + "' != '" + 9 + "'", value.equals(BigInteger.valueOf(9L)));
        } else {
            value = value.longValue();
            expected = 9L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.sid.sat;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.sid.sat + "' != '" + 25 + "'", value.equals(BigInteger.valueOf(25L)));
        } else {
            value = value.longValue();
            expected = 25L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.t_msg.tow;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.t_msg.tow + "' != '" + 223206 + "'",
                    value.equals(BigInteger.valueOf(223206L)));
        } else {
            value = value.longValue();
            expected = 223206L;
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
        org.junit.Assert.assertEquals(msg.tgd, -1.16124283522367477e-08, DELTA);
        value = msg.toc.tow;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.toc.tow + "' != '" + 226800 + "'",
                    value.equals(BigInteger.valueOf(226800L)));
        } else {
            value = value.longValue();
            expected = 226800L;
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
        value = msg.top.tow;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.top.tow + "' != '" + 212400 + "'",
                    value.equals(BigInteger.valueOf(212400L)));
        } else {
            value = value.longValue();
            expected = 212400L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.top.wn;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.top.wn + "' != '" + 2446 + "'",
                    value.equals(BigInteger.valueOf(2446L)));
        } else {
            value = value.longValue();
            expected = 2446L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.ura_ned0;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.ura_ned0 + "' != '" + -3 + "'",
                    value.equals(BigInteger.valueOf(-3L)));
        } else {
            value = value.longValue();
            expected = -3L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.ura_ned1;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.ura_ned1 + "' != '" + 1 + "'", value.equals(BigInteger.valueOf(1L)));
        } else {
            value = value.longValue();
            expected = 1L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.ura_ned2;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.ura_ned2 + "' != '" + 2 + "'", value.equals(BigInteger.valueOf(2L)));
        } else {
            value = value.longValue();
            expected = 2L;
            org.junit.Assert.assertEquals(value, expected);
        }

        org.junit.Assert.assertNotEquals("", msg.getFriendlyName());
    }

    @Test
    public void test2() throws Throwable {
        if (debug)
            System.out.format("%n%s%n", "auto_check_sbp_observation_MsgGPSCnavMt30Test.test2");
        byte[] payload =
                new byte[] {
                    (byte) 5, (byte) 1, (byte) 236, (byte) 103, (byte) 3, (byte) 0, (byte) 142,
                    (byte) 9, (byte) 0, (byte) 176, (byte) 61, (byte) 3, (byte) 0, (byte) 142,
                    (byte) 9, (byte) 254, (byte) 0, (byte) 3, (byte) 240, (byte) 117, (byte) 3,
                    (byte) 0, (byte) 142, (byte) 9, (byte) 0, (byte) 0, (byte) 0, (byte) 192,
                    (byte) 95, (byte) 216, (byte) 32, (byte) 191, (byte) 0, (byte) 64, (byte) 95,
                    (byte) 44, (byte) 0, (byte) 0, (byte) 0, (byte) 0, (byte) 0, (byte) 0,
                    (byte) 131, (byte) 177, (byte) 0, (byte) 0, (byte) 16, (byte) 176, (byte) 0,
                    (byte) 0, (byte) 205, (byte) 177, (byte) 0, (byte) 0, (byte) 0, (byte) 0,
                    (byte) 0, (byte) 0, (byte) 0, (byte) 0, (byte) 31, (byte) 0, (byte) 0,
                    (byte) 64, (byte) 50, (byte) 0, (byte) 0, (byte) 0, (byte) 50, (byte) 0,
                    (byte) 0, (byte) 128, (byte) 179, (byte) 0, (byte) 0, (byte) 0, (byte) 180,
                    (byte) 0, (byte) 0, (byte) 176, (byte) 71, (byte) 0, (byte) 0, (byte) 128,
                    (byte) 70, (byte) 0, (byte) 0, (byte) 64, (byte) 200, (byte) 0, (byte) 0,
                    (byte) 128, (byte) 199,
                };
        SBPMessage sbp = new SBPMessage(0xF080, 0x98, payload);
        MsgGPSCnavMt30 msg = new MsgGPSCnavMt30(sbp);
        JSONObject json = msg.toJSON();
        Number value;
        Number expected;
        org.junit.Assert.assertEquals(msg.af0, -1.28518760902807117e-04, DELTA);
        org.junit.Assert.assertEquals(msg.af1, 3.17257331516884733e-12, DELTA);
        org.junit.Assert.assertEquals(msg.af2, 0.00000000000000000e+00, DELTA);
        org.junit.Assert.assertEquals(msg.alpha0, 1.11758708953857422e-08, DELTA);
        org.junit.Assert.assertEquals(msg.alpha1, 7.45058059692382812e-09, DELTA);
        org.junit.Assert.assertEquals(msg.alpha2, -5.96046447753906250e-08, DELTA);
        org.junit.Assert.assertEquals(msg.alpha3, -1.19209289550781250e-07, DELTA);
        org.junit.Assert.assertEquals(msg.beta0, 9.01120000000000000e+04, DELTA);
        org.junit.Assert.assertEquals(msg.beta1, 1.63840000000000000e+04, DELTA);
        org.junit.Assert.assertEquals(msg.beta2, -1.96608000000000000e+05, DELTA);
        org.junit.Assert.assertEquals(msg.beta3, -6.55360000000000000e+04, DELTA);
        value = msg.flags;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.flags + "' != '" + 0 + "'", value.equals(BigInteger.valueOf(0L)));
        } else {
            value = value.longValue();
            expected = 0L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.gd_valid;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.gd_valid + "' != '" + 31 + "'",
                    value.equals(BigInteger.valueOf(31L)));
        } else {
            value = value.longValue();
            expected = 31L;
            org.junit.Assert.assertEquals(value, expected);
        }
        org.junit.Assert.assertEquals(msg.isc_l1ca, -5.23868948221206665e-10, DELTA);
        org.junit.Assert.assertEquals(msg.isc_l2c, -5.96628524363040924e-09, DELTA);
        org.junit.Assert.assertEquals(msg.isc_l5i5, 0.00000000000000000e+00, DELTA);
        org.junit.Assert.assertEquals(msg.isc_l5q5, 0.00000000000000000e+00, DELTA);
        value = msg.sid.code;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.sid.code + "' != '" + 1 + "'", value.equals(BigInteger.valueOf(1L)));
        } else {
            value = value.longValue();
            expected = 1L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.sid.sat;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.sid.sat + "' != '" + 5 + "'", value.equals(BigInteger.valueOf(5L)));
        } else {
            value = value.longValue();
            expected = 5L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.t_msg.tow;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.t_msg.tow + "' != '" + 223212 + "'",
                    value.equals(BigInteger.valueOf(223212L)));
        } else {
            value = value.longValue();
            expected = 223212L;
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
        org.junit.Assert.assertEquals(msg.tgd, -3.81260178983211517e-09, DELTA);
        value = msg.toc.tow;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.toc.tow + "' != '" + 226800 + "'",
                    value.equals(BigInteger.valueOf(226800L)));
        } else {
            value = value.longValue();
            expected = 226800L;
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
        value = msg.top.tow;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.top.tow + "' != '" + 212400 + "'",
                    value.equals(BigInteger.valueOf(212400L)));
        } else {
            value = value.longValue();
            expected = 212400L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.top.wn;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.top.wn + "' != '" + 2446 + "'",
                    value.equals(BigInteger.valueOf(2446L)));
        } else {
            value = value.longValue();
            expected = 2446L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.ura_ned0;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.ura_ned0 + "' != '" + -2 + "'",
                    value.equals(BigInteger.valueOf(-2L)));
        } else {
            value = value.longValue();
            expected = -2L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.ura_ned1;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.ura_ned1 + "' != '" + 0 + "'", value.equals(BigInteger.valueOf(0L)));
        } else {
            value = value.longValue();
            expected = 0L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.ura_ned2;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.ura_ned2 + "' != '" + 3 + "'", value.equals(BigInteger.valueOf(3L)));
        } else {
            value = value.longValue();
            expected = 3L;
            org.junit.Assert.assertEquals(value, expected);
        }

        org.junit.Assert.assertNotEquals("", msg.getFriendlyName());
    }

    @Test
    public void test3() throws Throwable {
        if (debug)
            System.out.format("%n%s%n", "auto_check_sbp_observation_MsgGPSCnavMt30Test.test3");
        byte[] payload =
                new byte[] {
                    (byte) 12, (byte) 1, (byte) 248, (byte) 103, (byte) 3, (byte) 0, (byte) 142,
                    (byte) 9, (byte) 0, (byte) 176, (byte) 61, (byte) 3, (byte) 0, (byte) 142,
                    (byte) 9, (byte) 252, (byte) 2, (byte) 1, (byte) 240, (byte) 117, (byte) 3,
                    (byte) 0, (byte) 142, (byte) 9, (byte) 0, (byte) 0, (byte) 0, (byte) 128,
                    (byte) 87, (byte) 204, (byte) 16, (byte) 63, (byte) 0, (byte) 0, (byte) 73,
                    (byte) 171, (byte) 0, (byte) 0, (byte) 0, (byte) 0, (byte) 0, (byte) 128,
                    (byte) 15, (byte) 50, (byte) 0, (byte) 0, (byte) 0, (byte) 0, (byte) 0,
                    (byte) 0, (byte) 158, (byte) 49, (byte) 0, (byte) 0, (byte) 143, (byte) 177,
                    (byte) 0, (byte) 0, (byte) 151, (byte) 177, (byte) 29, (byte) 0, (byte) 0,
                    (byte) 64, (byte) 50, (byte) 0, (byte) 0, (byte) 0, (byte) 50, (byte) 0,
                    (byte) 0, (byte) 128, (byte) 179, (byte) 0, (byte) 0, (byte) 0, (byte) 180,
                    (byte) 0, (byte) 0, (byte) 176, (byte) 71, (byte) 0, (byte) 0, (byte) 128,
                    (byte) 70, (byte) 0, (byte) 0, (byte) 64, (byte) 200, (byte) 0, (byte) 0,
                    (byte) 128, (byte) 199,
                };
        SBPMessage sbp = new SBPMessage(0xF080, 0x98, payload);
        MsgGPSCnavMt30 msg = new MsgGPSCnavMt30(sbp);
        JSONObject json = msg.toJSON();
        Number value;
        Number expected;
        org.junit.Assert.assertEquals(msg.af0, 6.40800863038748503e-05, DELTA);
        org.junit.Assert.assertEquals(msg.af1, -7.14095449438900687e-13, DELTA);
        org.junit.Assert.assertEquals(msg.af2, 0.00000000000000000e+00, DELTA);
        org.junit.Assert.assertEquals(msg.alpha0, 1.11758708953857422e-08, DELTA);
        org.junit.Assert.assertEquals(msg.alpha1, 7.45058059692382812e-09, DELTA);
        org.junit.Assert.assertEquals(msg.alpha2, -5.96046447753906250e-08, DELTA);
        org.junit.Assert.assertEquals(msg.alpha3, -1.19209289550781250e-07, DELTA);
        org.junit.Assert.assertEquals(msg.beta0, 9.01120000000000000e+04, DELTA);
        org.junit.Assert.assertEquals(msg.beta1, 1.63840000000000000e+04, DELTA);
        org.junit.Assert.assertEquals(msg.beta2, -1.96608000000000000e+05, DELTA);
        org.junit.Assert.assertEquals(msg.beta3, -6.55360000000000000e+04, DELTA);
        value = msg.flags;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.flags + "' != '" + 0 + "'", value.equals(BigInteger.valueOf(0L)));
        } else {
            value = value.longValue();
            expected = 0L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.gd_valid;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.gd_valid + "' != '" + 29 + "'",
                    value.equals(BigInteger.valueOf(29L)));
        } else {
            value = value.longValue();
            expected = 29L;
            org.junit.Assert.assertEquals(value, expected);
        }
        org.junit.Assert.assertEquals(msg.isc_l1ca, 0.00000000000000000e+00, DELTA);
        org.junit.Assert.assertEquals(msg.isc_l2c, 4.59840521216392517e-09, DELTA);
        org.junit.Assert.assertEquals(msg.isc_l5i5, -4.16184775531291962e-09, DELTA);
        org.junit.Assert.assertEquals(msg.isc_l5q5, -4.39467839896678925e-09, DELTA);
        value = msg.sid.code;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.sid.code + "' != '" + 1 + "'", value.equals(BigInteger.valueOf(1L)));
        } else {
            value = value.longValue();
            expected = 1L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.sid.sat;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.sid.sat + "' != '" + 12 + "'", value.equals(BigInteger.valueOf(12L)));
        } else {
            value = value.longValue();
            expected = 12L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.t_msg.tow;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.t_msg.tow + "' != '" + 223224 + "'",
                    value.equals(BigInteger.valueOf(223224L)));
        } else {
            value = value.longValue();
            expected = 223224L;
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
        org.junit.Assert.assertEquals(msg.tgd, 8.35279934108257294e-09, DELTA);
        value = msg.toc.tow;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.toc.tow + "' != '" + 226800 + "'",
                    value.equals(BigInteger.valueOf(226800L)));
        } else {
            value = value.longValue();
            expected = 226800L;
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
        value = msg.top.tow;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.top.tow + "' != '" + 212400 + "'",
                    value.equals(BigInteger.valueOf(212400L)));
        } else {
            value = value.longValue();
            expected = 212400L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.top.wn;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.top.wn + "' != '" + 2446 + "'",
                    value.equals(BigInteger.valueOf(2446L)));
        } else {
            value = value.longValue();
            expected = 2446L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.ura_ned0;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.ura_ned0 + "' != '" + -4 + "'",
                    value.equals(BigInteger.valueOf(-4L)));
        } else {
            value = value.longValue();
            expected = -4L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.ura_ned1;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.ura_ned1 + "' != '" + 2 + "'", value.equals(BigInteger.valueOf(2L)));
        } else {
            value = value.longValue();
            expected = 2L;
            org.junit.Assert.assertEquals(value, expected);
        }
        value = msg.ura_ned2;
        if (value instanceof BigInteger) {
            org.junit.Assert.assertTrue(
                    "'" + msg.ura_ned2 + "' != '" + 1 + "'", value.equals(BigInteger.valueOf(1L)));
        } else {
            value = value.longValue();
            expected = 1L;
            org.junit.Assert.assertEquals(value, expected);
        }

        org.junit.Assert.assertNotEquals("", msg.getFriendlyName());
    }
}
