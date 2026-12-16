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

/*****************************************************************************
 * Automatically generated from yaml/swiftnav/sbp/gnss.yaml
 * with generate.py. Please do not hand edit!
 *****************************************************************************/

#ifndef LIBSBP_GNSS_MACROS_H
#define LIBSBP_GNSS_MACROS_H

#define SBP_GNSSSIGNAL__MASK (0xffu)
#define SBP_GNSSSIGNAL__SHIFT (0u)
#define SBP_GNSSSIGNAL__GET(flags) \
  ((u8)((u8)((flags) >> SBP_GNSSSIGNAL__SHIFT) & SBP_GNSSSIGNAL__MASK))
#define SBP_GNSSSIGNAL__SET(flags, val)                                      \
  do {                                                                       \
    (flags) =                                                                \
        (u8)((flags & (~(SBP_GNSSSIGNAL__MASK << SBP_GNSSSIGNAL__SHIFT))) |  \
             (((val) & (SBP_GNSSSIGNAL__MASK)) << (SBP_GNSSSIGNAL__SHIFT))); \
  } while (0)

#define SBP_GNSSSIGNAL_GPS_L1CA (0)
#define SBP_GNSSSIGNAL_GPS_L2CM (1)
#define SBP_GNSSSIGNAL_SBAS_L1CA (2)
#define SBP_GNSSSIGNAL_GLO_L1CA (3)
#define SBP_GNSSSIGNAL_GLO_L2CA (4)
#define SBP_GNSSSIGNAL_GPS_L1P (5)
#define SBP_GNSSSIGNAL_GPS_L2P (6)
#define SBP_GNSSSIGNAL_GPS_L2CL (7)
#define SBP_GNSSSIGNAL_GPS_L2CX (8)
#define SBP_GNSSSIGNAL_GPS_L5I (9)
#define SBP_GNSSSIGNAL_GPS_L5Q (10)
#define SBP_GNSSSIGNAL_GPS_L5X (11)
#define SBP_GNSSSIGNAL_BDS2_B1 (12)
#define SBP_GNSSSIGNAL_BDS2_B2 (13)
#define SBP_GNSSSIGNAL_GAL_E1B (14)
#define SBP_GNSSSIGNAL_GAL_E1C (15)
#define SBP_GNSSSIGNAL_GAL_E1X (16)
#define SBP_GNSSSIGNAL_GAL_E6B (17)
#define SBP_GNSSSIGNAL_GAL_E6C (18)
#define SBP_GNSSSIGNAL_GAL_E6X (19)
#define SBP_GNSSSIGNAL_GAL_E7I (20)
#define SBP_GNSSSIGNAL_GAL_E7Q (21)
#define SBP_GNSSSIGNAL_GAL_E7X (22)
#define SBP_GNSSSIGNAL_GAL_E8I (23)
#define SBP_GNSSSIGNAL_GAL_E8Q (24)
#define SBP_GNSSSIGNAL_GAL_E8X (25)
#define SBP_GNSSSIGNAL_GAL_E5I (26)
#define SBP_GNSSSIGNAL_GAL_E5Q (27)
#define SBP_GNSSSIGNAL_GAL_E5X (28)
#define SBP_GNSSSIGNAL_GLO_L1P (29)
#define SBP_GNSSSIGNAL_GLO_L2P (30)
#define SBP_GNSSSIGNAL_QZS_L1CA (31)
#define SBP_GNSSSIGNAL_QZS_L1CI (32)
#define SBP_GNSSSIGNAL_QZS_L1CQ (33)
#define SBP_GNSSSIGNAL_QZS_L1CX (34)
#define SBP_GNSSSIGNAL_QZS_L2CM (35)
#define SBP_GNSSSIGNAL_QZS_L2CL (36)
#define SBP_GNSSSIGNAL_QZS_L2CX (37)
#define SBP_GNSSSIGNAL_QZS_L5I (38)
#define SBP_GNSSSIGNAL_QZS_L5Q (39)
#define SBP_GNSSSIGNAL_QZS_L5X (40)
#define SBP_GNSSSIGNAL_SBAS_L5I (41)
#define SBP_GNSSSIGNAL_SBAS_L5Q (42)
#define SBP_GNSSSIGNAL_SBAS_L5X (43)
#define SBP_GNSSSIGNAL_BDS3_B1CI (44)
#define SBP_GNSSSIGNAL_BDS3_B1CQ (45)
#define SBP_GNSSSIGNAL_BDS3_B1CX (46)
#define SBP_GNSSSIGNAL_BDS3_B2A (47)
#define SBP_GNSSSIGNAL_BDS3_B5Q (48)
#define SBP_GNSSSIGNAL_BDS3_B5X (49)
#define SBP_GNSSSIGNAL_BDS3_B7I (50)
#define SBP_GNSSSIGNAL_BDS3_B7Q (51)
#define SBP_GNSSSIGNAL_BDS3_B7X (52)
#define SBP_GNSSSIGNAL_BDS3_B3I (53)
#define SBP_GNSSSIGNAL_BDS3_B3Q (54)
#define SBP_GNSSSIGNAL_BDS3_B3X (55)
#define SBP_GNSSSIGNAL_GPS_L1CI (56)
#define SBP_GNSSSIGNAL_GPS_L1CQ (57)
#define SBP_GNSSSIGNAL_GPS_L1CX (58)
/**
 * Encoded length of sbp_gnss_signal_t
 */
#define SBP_GNSS_SIGNAL_ENCODED_LEN 2u

#define SBP_SVID__MASK (0xffu)
#define SBP_SVID__SHIFT (0u)
#define SBP_SVID__GET(flags) \
  ((u8)((u8)((flags) >> SBP_SVID__SHIFT) & SBP_SVID__MASK))
#define SBP_SVID__SET(flags, val)                                      \
  do {                                                                 \
    (flags) = (u8)((flags & (~(SBP_SVID__MASK << SBP_SVID__SHIFT))) |  \
                   (((val) & (SBP_SVID__MASK)) << (SBP_SVID__SHIFT))); \
  } while (0)

#define SBP_SVID_GPS (0)
#define SBP_SVID_BDS (3)
#define SBP_SVID_QZS (4)
#define SBP_SVID_GAL (5)
/**
 * Encoded length of sbp_sv_id_t
 */
#define SBP_SV_ID_ENCODED_LEN 2u

#define SBP_GNSSSIGNALDEP__MASK (0xffu)
#define SBP_GNSSSIGNALDEP__SHIFT (0u)
#define SBP_GNSSSIGNALDEP__GET(flags) \
  ((u8)((u8)((flags) >> SBP_GNSSSIGNALDEP__SHIFT) & SBP_GNSSSIGNALDEP__MASK))
#define SBP_GNSSSIGNALDEP__SET(flags, val)                                    \
  do {                                                                        \
    (flags) = (u8)(                                                           \
        (flags & (~(SBP_GNSSSIGNALDEP__MASK << SBP_GNSSSIGNALDEP__SHIFT))) |  \
        (((val) & (SBP_GNSSSIGNALDEP__MASK)) << (SBP_GNSSSIGNALDEP__SHIFT))); \
  } while (0)

#define SBP_GNSSSIGNALDEP_GPS_L1CA (0)
#define SBP_GNSSSIGNALDEP_GPS_L2CM (1)
#define SBP_GNSSSIGNALDEP_SBAS_L1CA (2)
#define SBP_GNSSSIGNALDEP_GLO_L1CA (3)
#define SBP_GNSSSIGNALDEP_GLO_L2CA (4)
#define SBP_GNSSSIGNALDEP_GPS_L1P (5)
#define SBP_GNSSSIGNALDEP_GPS_L2P (6)
/**
 * Encoded length of sbp_gnss_signal_dep_t
 */
#define SBP_GNSS_SIGNAL_DEP_ENCODED_LEN 4u

/**
 * Encoded length of sbp_gps_time_dep_t
 */
#define SBP_GPS_TIME_DEP_ENCODED_LEN 6u

/**
 * Encoded length of sbp_gps_time_sec_t
 */
#define SBP_GPS_TIME_SEC_ENCODED_LEN 6u

/**
 * Encoded length of sbp_gps_time_t
 */
#define SBP_GPS_TIME_ENCODED_LEN 10u

/**
 * Encoded length of sbp_carrier_phase_t
 */
#define SBP_CARRIER_PHASE_ENCODED_LEN 5u

#endif /* LIBSBP_GNSS_MACROS_H */
