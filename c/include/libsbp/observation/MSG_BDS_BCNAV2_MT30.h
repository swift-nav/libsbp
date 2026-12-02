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
 * Automatically generated from yaml/swiftnav/sbp/observation.yaml
 * with generate.py. Please do not hand edit!
 *****************************************************************************/

#ifndef LIBSBP_OBSERVATION_MSG_BDS_BCNAV2_MT30_H
#define LIBSBP_OBSERVATION_MSG_BDS_BCNAV2_MT30_H

#include <math.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include <libsbp/common.h>
#include <libsbp/gnss/GPSTimeSec.h>
#include <libsbp/gnss/GnssSignal.h>
#include <libsbp/observation_macros.h>
#include <libsbp/string/sbp_string.h>

#ifdef __cplusplus
extern "C" {
#endif

/******************************************************************************
 *
 * SBP_MSG_BDS_BCNAV2_MT30
 *
 *****************************************************************************/
/** BDS B-CNAV2 message type 30 (clock, group delay and ionosphere)
 *
 * The decoded content of one BeiDou B-CNAV2 message of type 30, broadcast on
 * the B2a data component (BDS-SIS-ICD-B2a-1.0 Figure 6-5). A decoder sends one
 * message for each type 30 message that it receives, with no data from other
 * message types. Each value is the broadcast value multiplied by the scale
 * factor of the ICD, with no loss of resolution: each float field holds a
 * broadcast value of at most 24 significant bits, which a float keeps exactly.
 * All times are GPS time (BDT plus 14 s, with GPS week numbers), as in
 * MSG_EPHEMERIS_BDS. The clock correction uses the algorithm of section 7.5.2
 * with the parameters of Table 7-5. The clock correction includes the group
 * delay of the B3I signal. The group delay parameters (section 7.6, Table 7-6)
 * give the B1C and B2a signals relative to B3I, with the sign as broadcast: a
 * single-frequency user corrects the satellite code phase offset t_SV by
 * subtracting TGD_B2ap on the B2a pilot component, and by subtracting TGD_B2ap
 * and ISC_B2ad on the B2a data component (equations 7-4 and 7-5). A
 * single-frequency user of the B1C pilot component subtracts TGD_B1Cp
 * (BDS-SIS-ICD-B1C-1.0 section 7.6.2). This sign convention is not the same as
 * for GPS. ISC_B1Cd is not in this message: only B-CNAV1 carries it. The
 * ionospheric parameters are those of the BeiDou Global Ionospheric delay
 * correction Model (BDGIM), section 7.8 (Table 7-10).
 */
typedef struct {
  /**
   * Satellite PRN and the signal that carried the message, for example the B2a
   * data component
   */
  sbp_gnss_signal_t sid;

  /**
   * Transmission time of the start of this message, in GPS time. The message
   * SOW times 3 s gives the start of this message in BDT (section 7.3), thus
   * t_msg is SOW times 3 s plus 14 s. Message type 30 has no week number, thus
   * the week comes from the time of reception; a result after the end of the
   * week is in the next week.
   */
  sbp_gps_time_sec_t t_msg;

  /**
   * Satellite health status (section 7.14, Table 7-22)
   */
  u8 health;

  /**
   * Satellite integrity status flags of the B2a and B1C signals (section 7.15,
   * Table 7-23)
   */
  u8 integrity;

  /**
   * Signal in space monitoring accuracy index SISMAI, 0 to 15 (section 7.17)
   */
  u8 sismai;

  /**
   * Clock correction parameters reference time (section 7.5.1), in GPS time.
   * The week puts toc within half a week of t_msg.
   */
  sbp_gps_time_sec_t toc;

  /**
   * Satellite clock time bias correction coefficient [s]
   */
  float a0;

  /**
   * Satellite clock time drift correction coefficient [s/s]
   */
  float a1;

  /**
   * Satellite clock time drift rate correction coefficient [s/s^2]
   */
  float a2;

  /**
   * Issue of data, clock, 0 to 1023 (section 7.4.2)
   */
  u16 iodc;

  /**
   * Group delay differential between the B2a pilot component and B3I [s]
   */
  float tgd_b2ap;

  /**
   * Group delay differential between the B2a data and pilot components [s]
   */
  float isc_b2ad;

  /**
   * Group delay differential between the B1C pilot component and B3I [s]
   */
  float tgd_b1cp;

  /**
   * Validity of the group delay fields. A bit is 1 when the decoder decoded the
   * field and the value is usable. BDS-SIS-ICD-B2a-1.0 defines no broadcast
   * value that marks a group delay as not available, and a broadcast 0 is a
   * valid value. When a bit is 0, the field is 0.
   */
  u8 gd_valid;

  /**
   * BDGIM parameter alpha_1 [TECU]
   */
  float alpha1;

  /**
   * BDGIM parameter alpha_2 [TECU]
   */
  float alpha2;

  /**
   * BDGIM parameter alpha_3 [TECU]
   */
  float alpha3;

  /**
   * BDGIM parameter alpha_4 [TECU]
   */
  float alpha4;

  /**
   * BDGIM parameter alpha_5. The scale factor of the ICD for this parameter is
   * negative (-2^-3). [TECU]
   */
  float alpha5;

  /**
   * BDGIM parameter alpha_6 [TECU]
   */
  float alpha6;

  /**
   * BDGIM parameter alpha_7 [TECU]
   */
  float alpha7;

  /**
   * BDGIM parameter alpha_8 [TECU]
   */
  float alpha8;

  /**
   * BDGIM parameter alpha_9 [TECU]
   */
  float alpha9;
} sbp_msg_bds_bcnav2_mt30_t;

/**
 * Get encoded size of an instance of sbp_msg_bds_bcnav2_mt30_t
 *
 * @param msg sbp_msg_bds_bcnav2_mt30_t instance
 * @return Length of on-wire representation
 */
static inline size_t sbp_msg_bds_bcnav2_mt30_encoded_len(
    const sbp_msg_bds_bcnav2_mt30_t *msg) {
  (void)msg;
  return SBP_MSG_BDS_BCNAV2_MT30_ENCODED_LEN;
}

/**
 * Encode an instance of sbp_msg_bds_bcnav2_mt30_t to wire representation
 *
 * This function encodes the given instance in to the user provided buffer. The
 * buffer provided to this function must be large enough to store the encoded
 * message otherwise it will return SBP_ENCODE_ERROR without writing anything to
 * the buffer.
 *
 * Specify the length of the destination buffer in the \p len parameter. If
 * non-null the number of bytes written to the buffer will be returned in \p
 * n_written.
 *
 * @param buf Destination buffer
 * @param len Length of \p buf
 * @param n_written If not null, on success will be set to the number of bytes
 * written to \p buf
 * @param msg Instance of sbp_msg_bds_bcnav2_mt30_t to encode
 * @return SBP_OK on success, or other libsbp error code
 */
SBP_EXPORT s8
sbp_msg_bds_bcnav2_mt30_encode(uint8_t *buf, uint8_t len, uint8_t *n_written,
                               const sbp_msg_bds_bcnav2_mt30_t *msg);

/**
 * Decode an instance of sbp_msg_bds_bcnav2_mt30_t from wire representation
 *
 * This function decodes the wire representation of a sbp_msg_bds_bcnav2_mt30_t
 * message to the given instance. The caller must specify the length of the
 * buffer in the \p len parameter. If non-null the number of bytes read from the
 * buffer will be returned in \p n_read.
 *
 * @param buf Wire representation of the sbp_msg_bds_bcnav2_mt30_t instance
 * @param len Length of \p buf
 * @param n_read If not null, on success will be set to the number of bytes read
 * from \p buf
 * @param msg Destination
 * @return SBP_OK on success, or other libsbp error code
 */
SBP_EXPORT s8 sbp_msg_bds_bcnav2_mt30_decode(const uint8_t *buf, uint8_t len,
                                             uint8_t *n_read,
                                             sbp_msg_bds_bcnav2_mt30_t *msg);
/**
 * Send an instance of sbp_msg_bds_bcnav2_mt30_t with the given write function
 *
 * An equivalent of #sbp_message_send which operates specifically on
 * sbp_msg_bds_bcnav2_mt30_t
 *
 * The given message will be encoded to wire representation and passed in to the
 * given write function callback. The write callback will be called several
 * times for each invocation of this function.
 *
 * @param s SBP state
 * @param sender_id SBP sender id
 * @param msg Message to send
 * @param write Write function
 * @return SBP_OK on success, or other libsbp error code
 */
SBP_EXPORT s8 sbp_msg_bds_bcnav2_mt30_send(sbp_state_t *s, u16 sender_id,
                                           const sbp_msg_bds_bcnav2_mt30_t *msg,
                                           sbp_write_fn_t write);

/**
 * Compare two instances of sbp_msg_bds_bcnav2_mt30_t
 *
 * The two instances will be compared and a value returned consistent with the
 * return codes of comparison functions from the C standard library
 *
 * 0 will be returned if \p a and \p b are considered equal
 * A value less than 0 will be returned if \p a is considered to be less than \p
 * b A value greater than 0 will be returned if \p b is considered to be greater
 * than \p b
 *
 * @param a sbp_msg_bds_bcnav2_mt30_t instance
 * @param b sbp_msg_bds_bcnav2_mt30_t instance
 * @return 0, <0, >0
 */
SBP_EXPORT int sbp_msg_bds_bcnav2_mt30_cmp(const sbp_msg_bds_bcnav2_mt30_t *a,
                                           const sbp_msg_bds_bcnav2_mt30_t *b);

#ifdef __cplusplus
}

static inline bool operator==(const sbp_msg_bds_bcnav2_mt30_t &lhs,
                              const sbp_msg_bds_bcnav2_mt30_t &rhs) {
  return sbp_msg_bds_bcnav2_mt30_cmp(&lhs, &rhs) == 0;
}

static inline bool operator!=(const sbp_msg_bds_bcnav2_mt30_t &lhs,
                              const sbp_msg_bds_bcnav2_mt30_t &rhs) {
  return sbp_msg_bds_bcnav2_mt30_cmp(&lhs, &rhs) != 0;
}

static inline bool operator<(const sbp_msg_bds_bcnav2_mt30_t &lhs,
                             const sbp_msg_bds_bcnav2_mt30_t &rhs) {
  return sbp_msg_bds_bcnav2_mt30_cmp(&lhs, &rhs) < 0;
}

static inline bool operator<=(const sbp_msg_bds_bcnav2_mt30_t &lhs,
                              const sbp_msg_bds_bcnav2_mt30_t &rhs) {
  return sbp_msg_bds_bcnav2_mt30_cmp(&lhs, &rhs) <= 0;
}

static inline bool operator>(const sbp_msg_bds_bcnav2_mt30_t &lhs,
                             const sbp_msg_bds_bcnav2_mt30_t &rhs) {
  return sbp_msg_bds_bcnav2_mt30_cmp(&lhs, &rhs) > 0;
}

static inline bool operator>=(const sbp_msg_bds_bcnav2_mt30_t &lhs,
                              const sbp_msg_bds_bcnav2_mt30_t &rhs) {
  return sbp_msg_bds_bcnav2_mt30_cmp(&lhs, &rhs) >= 0;
}

#endif  // ifdef __cplusplus

#endif /* LIBSBP_OBSERVATION_MSG_BDS_BCNAV2_MT30_H */
