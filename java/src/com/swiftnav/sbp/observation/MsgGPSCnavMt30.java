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
 * SBP class for message MSG_GPS_CNAV_MT30 (0x0098).
 *
 * <p>You can have MSG_GPS_CNAV_MT30 inherent its fields directly from an inherited SBP object, or
 * construct it inline using a dict of its fields.
 *
 * <p>The decoded content of one GPS civil navigation (CNAV) message of type 30 (clock, ionosphere
 * and group delay), broadcast on L2C (IS-GPS-200N Figure 30-3) or on L5 (IS-GPS-705J Figure 20-3).
 * This message is for GPS satellites only. A decoder sends one message for each type 30 message
 * that it receives, with no data from other message types. MSG_GROUP_DELAY carries T_GD, ISC_L1CA
 * and ISC_L2C of the same message type in broadcast units; this message carries the full content of
 * the message type. Each value is the broadcast value multiplied by the scale factor of the ICD,
 * with no loss of resolution: each float field holds a broadcast value of at most 24 significant
 * bits, which a float keeps exactly. The SV clock correction uses the algorithm of IS-GPS-200N
 * 20.3.3.3.3.1 with the parameters of 30.3.3.2 (Table 30-III). The group delay parameters are those
 * of IS-GPS-200N 30.3.3.3.1.1 (Table 30-IV) and IS-GPS-705J 20.3.3.3.1.2 (Table 20-IV), with the
 * sign as broadcast: a single-frequency user of signal x corrects the SV code phase offset t_SV by
 * subtracting T_GD and adding ISC_x (IS-GPS-200N 30.3.3.3.1.1.1, IS-GPS-705J 20.3.3.3.1.2.1). The
 * ionospheric parameters are those of the single-frequency model of IS-GPS-200N 20.3.3.5.2.5, with
 * the scale factors of Table 20-X (30.3.3.3.1.2).
 */
public class MsgGPSCnavMt30 extends SBPMessage {
    public static final int TYPE = 0x0098;

    /** Satellite PRN and the signal that carried the message, for example GPS L2CM or GPS L5I */
    public GnssSignal sid;

    /**
     * Transmission time of the start of this message, in GPS time. The message TOW count times 6 s
     * gives the start of the next message (IS- GPS-200N 30.3.3, IS-GPS-705J 20.3.3), thus t_msg is
     * the TOW count times 6 s, minus 12 s on L2C (CM) and minus 6 s on L5. Message type 30 has no
     * full week number, thus the week comes from the time of reception; a result before the start
     * of the week is in the previous week.
     */
    public GPSTimeSec t_msg;

    /** Status flags of the message */
    public int flags;

    /**
     * CEI data sequence propagation time (IS-GPS-200N 30.3.3.2.1.2). The week is the broadcast
     * 8-bit week number WN_OP (30.3.3.3.1.3) extended to a full week number: the latest week, not
     * after the week of t_msg, with these 8 LSBs. A top after t_msg shows that the broadcast data
     * are not consistent.
     */
    public GPSTimeSec top;

    /** Non-elevation-dependent accuracy index URA_NED0, -16 to 15 (IS- GPS-200N 30.3.3.2.4) */
    public int ura_ned0;

    /** Non-elevation-dependent accuracy change index URA_NED1, 0 to 7 (IS- GPS-200N 30.3.3.2.4) */
    public int ura_ned1;

    /**
     * Non-elevation-dependent accuracy change rate index URA_NED2, 0 to 7 (IS-GPS-200N 30.3.3.2.4)
     */
    public int ura_ned2;

    /**
     * Clock data reference time (IS-GPS-200N 30.3.3.2.1.1). The week puts toc within half a week of
     * t_msg.
     */
    public GPSTimeSec toc;

    /**
     * SV clock bias correction coefficient. This field is a double because the 26-bit broadcast
     * value does not fit in a float.
     */
    public double af0;

    /** SV clock drift correction coefficient */
    public float af1;

    /** SV clock drift rate correction coefficient */
    public float af2;

    /** Group delay differential T_GD between L1 P(Y) and L2 P(Y) */
    public float tgd;

    /** Inter-signal correction between L1 P(Y) and L1 C/A */
    public float isc_l1ca;

    /** Inter-signal correction between L1 P(Y) and L2C */
    public float isc_l2c;

    /** Inter-signal correction between L1 P(Y) and L5 I5 */
    public float isc_l5i5;

    /** Inter-signal correction between L1 P(Y) and L5 Q5 */
    public float isc_l5q5;

    /**
     * Validity of the group delay fields. A bit is 1 when the decoder decoded the field and the
     * value is usable. IS-GPS-200N and IS-GPS-705J define no broadcast value that marks a group
     * delay as not available, and a broadcast 0 is a valid value: block IIR-M satellites, which
     * have no L5 signal, broadcast 0 for ISC_L5I5 and ISC_L5Q5. Earlier revisions of these ICDs
     * defined the bit string 1000000000000 as a group delay value that is not available. A decoder
     * clears the bit of a field that holds this bit string. When a bit is 0, the field is 0.
     */
    public int gd_valid;

    /** Ionospheric parameter alpha_0 */
    public float alpha0;

    /** Ionospheric parameter alpha_1 */
    public float alpha1;

    /** Ionospheric parameter alpha_2 */
    public float alpha2;

    /** Ionospheric parameter alpha_3 */
    public float alpha3;

    /** Ionospheric parameter beta_0 */
    public float beta0;

    /** Ionospheric parameter beta_1 */
    public float beta1;

    /** Ionospheric parameter beta_2 */
    public float beta2;

    /** Ionospheric parameter beta_3 */
    public float beta3;

    public MsgGPSCnavMt30(int sender) {
        super(sender, TYPE);
    }

    public MsgGPSCnavMt30() {
        super(TYPE);
    }

    public MsgGPSCnavMt30(SBPMessage msg) throws SBPBinaryException {
        super(msg);
        if (msg.type != TYPE)
            throw new SBPBinaryException(
                    "Type mismatch for MsgGPSCnavMt30, expected 152, actual " + msg.type);
    }

    @Override
    protected void parse(Parser parser) throws SBPBinaryException {
        /* Parse fields from binary */
        sid = new GnssSignal().parse(parser);
        t_msg = new GPSTimeSec().parse(parser);
        flags = parser.getU8();
        top = new GPSTimeSec().parse(parser);
        ura_ned0 = parser.getS8();
        ura_ned1 = parser.getU8();
        ura_ned2 = parser.getU8();
        toc = new GPSTimeSec().parse(parser);
        af0 = parser.getDouble();
        af1 = parser.getFloat();
        af2 = parser.getFloat();
        tgd = parser.getFloat();
        isc_l1ca = parser.getFloat();
        isc_l2c = parser.getFloat();
        isc_l5i5 = parser.getFloat();
        isc_l5q5 = parser.getFloat();
        gd_valid = parser.getU8();
        alpha0 = parser.getFloat();
        alpha1 = parser.getFloat();
        alpha2 = parser.getFloat();
        alpha3 = parser.getFloat();
        beta0 = parser.getFloat();
        beta1 = parser.getFloat();
        beta2 = parser.getFloat();
        beta3 = parser.getFloat();
    }

    @Override
    protected void build(Builder builder) {
        sid.build(builder);
        t_msg.build(builder);
        builder.putU8(flags);
        top.build(builder);
        builder.putS8(ura_ned0);
        builder.putU8(ura_ned1);
        builder.putU8(ura_ned2);
        toc.build(builder);
        builder.putDouble(af0);
        builder.putFloat(af1);
        builder.putFloat(af2);
        builder.putFloat(tgd);
        builder.putFloat(isc_l1ca);
        builder.putFloat(isc_l2c);
        builder.putFloat(isc_l5i5);
        builder.putFloat(isc_l5q5);
        builder.putU8(gd_valid);
        builder.putFloat(alpha0);
        builder.putFloat(alpha1);
        builder.putFloat(alpha2);
        builder.putFloat(alpha3);
        builder.putFloat(beta0);
        builder.putFloat(beta1);
        builder.putFloat(beta2);
        builder.putFloat(beta3);
    }

    @Override
    public JSONObject toJSON() {
        JSONObject obj = super.toJSON();
        obj.put("sid", sid.toJSON());
        obj.put("t_msg", t_msg.toJSON());
        obj.put("flags", flags);
        obj.put("top", top.toJSON());
        obj.put("ura_ned0", ura_ned0);
        obj.put("ura_ned1", ura_ned1);
        obj.put("ura_ned2", ura_ned2);
        obj.put("toc", toc.toJSON());
        obj.put("af0", af0);
        obj.put("af1", af1);
        obj.put("af2", af2);
        obj.put("tgd", tgd);
        obj.put("isc_l1ca", isc_l1ca);
        obj.put("isc_l2c", isc_l2c);
        obj.put("isc_l5i5", isc_l5i5);
        obj.put("isc_l5q5", isc_l5q5);
        obj.put("gd_valid", gd_valid);
        obj.put("alpha0", alpha0);
        obj.put("alpha1", alpha1);
        obj.put("alpha2", alpha2);
        obj.put("alpha3", alpha3);
        obj.put("beta0", beta0);
        obj.put("beta1", beta1);
        obj.put("beta2", beta2);
        obj.put("beta3", beta3);
        return obj;
    }

    @Override
    public String getFriendlyName() {
        return "GPS CNAV MT30";
    }
}
