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
package com.swiftnav.sbp.observation;

// This file was auto-generated from yaml/swiftnav/sbp/observation.yaml by generate.py.
// Do not modify by hand!


import com.swiftnav.sbp.SBPBinaryException;
import com.swiftnav.sbp.SBPMessage;
import com.swiftnav.sbp.gnss.*;
import org.json.JSONObject;

/**
 * SBP class for message MSG_BDS_BCNAV2_MT30 (0x009A).
 *
 * <p>You can have MSG_BDS_BCNAV2_MT30 inherent its fields directly from an inherited SBP object, or
 * construct it inline using a dict of its fields.
 *
 * <p>The decoded content of one BeiDou B-CNAV2 message of type 30, broadcast on the B2a data
 * component (BDS-SIS-ICD-B2a-1.0 Figure 6-5). A decoder sends one message for each type 30 message
 * that it receives, with no data from other message types. Each value is the broadcast value
 * multiplied by the scale factor of the ICD, with no loss of resolution: each float field holds a
 * broadcast value of at most 24 significant bits, which a float keeps exactly. All times are GPS
 * time (BDT plus 14 s, with GPS week numbers), as in MSG_EPHEMERIS_BDS. The clock correction uses
 * the algorithm of section 7.5.2 with the parameters of Table 7-5. The clock correction includes
 * the group delay of the B3I signal. The group delay parameters (section 7.6, Table 7-6) give the
 * B1C and B2a signals relative to B3I, with the sign as broadcast: a single-frequency user corrects
 * the satellite code phase offset t_SV by subtracting TGD_B2ap on the B2a pilot component, and by
 * subtracting TGD_B2ap and ISC_B2ad on the B2a data component (equations 7-4 and 7-5). A
 * single-frequency user of the B1C pilot component subtracts TGD_B1Cp (BDS- SIS-ICD-B1C-1.0 section
 * 7.6.2). This sign convention is not the same as for GPS. ISC_B1Cd is not in this message: only
 * B-CNAV1 carries it. The ionospheric parameters are those of the BeiDou Global Ionospheric delay
 * correction Model (BDGIM), section 7.8 (Table 7-10).
 */
public class MsgBdsBcnav2Mt30 extends SBPMessage {
    public static final int TYPE = 0x009A;

    /** Satellite PRN and the signal that carried the message, for example the B2a data component */
    public GnssSignal sid;

    /**
     * Transmission time of the start of this message, in GPS time. The message SOW times 3 s gives
     * the start of this message in BDT (section 7.3), thus t_msg is SOW times 3 s plus 14 s.
     * Message type 30 has no week number, thus the week comes from the time of reception; a result
     * after the end of the week is in the next week.
     */
    public GPSTimeSec t_msg;

    /** Satellite health status (section 7.14, Table 7-22) */
    public int health;

    /** Satellite integrity status flags of the B2a and B1C signals (section 7.15, Table 7-23) */
    public int integrity;

    /** Signal in space monitoring accuracy index SISMAI, 0 to 15 (section 7.17) */
    public int sismai;

    /**
     * Clock correction parameters reference time (section 7.5.1), in GPS time. The week puts toc
     * within half a week of t_msg.
     */
    public GPSTimeSec toc;

    /** Satellite clock time bias correction coefficient */
    public float a0;

    /** Satellite clock time drift correction coefficient */
    public float a1;

    /** Satellite clock time drift rate correction coefficient */
    public float a2;

    /** Issue of data, clock, 0 to 1023 (section 7.4.2) */
    public int iodc;

    /** Group delay differential between the B2a pilot component and B3I */
    public float tgd_b2ap;

    /** Group delay differential between the B2a data and pilot components */
    public float isc_b2ad;

    /** Group delay differential between the B1C pilot component and B3I */
    public float tgd_b1cp;

    /**
     * Validity of the group delay fields. A bit is 1 when the decoder decoded the field and the
     * value is usable. BDS-SIS-ICD-B2a-1.0 defines no broadcast value that marks a group delay as
     * not available, and a broadcast 0 is a valid value. When a bit is 0, the field is 0.
     */
    public int gd_valid;

    /** BDGIM parameter alpha_1 */
    public float alpha1;

    /** BDGIM parameter alpha_2 */
    public float alpha2;

    /** BDGIM parameter alpha_3 */
    public float alpha3;

    /** BDGIM parameter alpha_4 */
    public float alpha4;

    /**
     * BDGIM parameter alpha_5. The scale factor of the ICD for this parameter is negative (-2^-3).
     */
    public float alpha5;

    /** BDGIM parameter alpha_6 */
    public float alpha6;

    /** BDGIM parameter alpha_7 */
    public float alpha7;

    /** BDGIM parameter alpha_8 */
    public float alpha8;

    /** BDGIM parameter alpha_9 */
    public float alpha9;

    public MsgBdsBcnav2Mt30(int sender) {
        super(sender, TYPE);
    }

    public MsgBdsBcnav2Mt30() {
        super(TYPE);
    }

    public MsgBdsBcnav2Mt30(SBPMessage msg) throws SBPBinaryException {
        super(msg);
        if (msg.type != TYPE)
            throw new SBPBinaryException(
                    "Type mismatch for MsgBdsBcnav2Mt30, expected 154, actual " + msg.type);
    }

    @Override
    protected void parse(Parser parser) throws SBPBinaryException {
        /* Parse fields from binary */
        sid = new GnssSignal().parse(parser);
        t_msg = new GPSTimeSec().parse(parser);
        health = parser.getU8();
        integrity = parser.getU8();
        sismai = parser.getU8();
        toc = new GPSTimeSec().parse(parser);
        a0 = parser.getFloat();
        a1 = parser.getFloat();
        a2 = parser.getFloat();
        iodc = parser.getU16();
        tgd_b2ap = parser.getFloat();
        isc_b2ad = parser.getFloat();
        tgd_b1cp = parser.getFloat();
        gd_valid = parser.getU8();
        alpha1 = parser.getFloat();
        alpha2 = parser.getFloat();
        alpha3 = parser.getFloat();
        alpha4 = parser.getFloat();
        alpha5 = parser.getFloat();
        alpha6 = parser.getFloat();
        alpha7 = parser.getFloat();
        alpha8 = parser.getFloat();
        alpha9 = parser.getFloat();
    }

    @Override
    protected void build(Builder builder) {
        sid.build(builder);
        t_msg.build(builder);
        builder.putU8(health);
        builder.putU8(integrity);
        builder.putU8(sismai);
        toc.build(builder);
        builder.putFloat(a0);
        builder.putFloat(a1);
        builder.putFloat(a2);
        builder.putU16(iodc);
        builder.putFloat(tgd_b2ap);
        builder.putFloat(isc_b2ad);
        builder.putFloat(tgd_b1cp);
        builder.putU8(gd_valid);
        builder.putFloat(alpha1);
        builder.putFloat(alpha2);
        builder.putFloat(alpha3);
        builder.putFloat(alpha4);
        builder.putFloat(alpha5);
        builder.putFloat(alpha6);
        builder.putFloat(alpha7);
        builder.putFloat(alpha8);
        builder.putFloat(alpha9);
    }

    @Override
    public JSONObject toJSON() {
        JSONObject obj = super.toJSON();
        obj.put("sid", sid.toJSON());
        obj.put("t_msg", t_msg.toJSON());
        obj.put("health", health);
        obj.put("integrity", integrity);
        obj.put("sismai", sismai);
        obj.put("toc", toc.toJSON());
        obj.put("a0", a0);
        obj.put("a1", a1);
        obj.put("a2", a2);
        obj.put("iodc", iodc);
        obj.put("tgd_b2ap", tgd_b2ap);
        obj.put("isc_b2ad", isc_b2ad);
        obj.put("tgd_b1cp", tgd_b1cp);
        obj.put("gd_valid", gd_valid);
        obj.put("alpha1", alpha1);
        obj.put("alpha2", alpha2);
        obj.put("alpha3", alpha3);
        obj.put("alpha4", alpha4);
        obj.put("alpha5", alpha5);
        obj.put("alpha6", alpha6);
        obj.put("alpha7", alpha7);
        obj.put("alpha8", alpha8);
        obj.put("alpha9", alpha9);
        return obj;
    }

    @Override
    public String getFriendlyName() {
        return "BDS BCNAV2 MT30";
    }
}
