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

#ifndef LIBSBP_OBSERVATION_MSG_GPS_CNAV_MT30_H
#define LIBSBP_OBSERVATION_MSG_GPS_CNAV_MT30_H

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
 * SBP_MSG_GPS_CNAV_MT30
 *
 *****************************************************************************/
/** GPS CNAV message type 30 (clock, ionosphere and group delay)
 *
 * The decoded content of one GPS civil navigation (CNAV) message of type 30
 * (clock, ionosphere and group delay), broadcast on L2C (IS-GPS-200N Figure
 * 30-3) or on L5 (IS-GPS-705J Figure 20-3). This message is for GPS satellites
 * only. A decoder sends one message for each type 30 message that it receives,
 * with no data from other message types. MSG_GROUP_DELAY carries T_GD, ISC_L1CA
 * and ISC_L2C of the same message type in broadcast units; this message carries
 * the full content of the message type. Each value is the broadcast value
 * multiplied by the scale factor of the ICD, with no loss of resolution: each
 * float field holds a broadcast value of at most 24 significant bits, which a
 * float keeps exactly. The SV clock correction uses the algorithm of
 * IS-GPS-200N 20.3.3.3.3.1 with the parameters of 30.3.3.2 (Table 30-III). The
 * group delay parameters are those of IS-GPS-200N 30.3.3.3.1.1 (Table 30-IV)
 * and IS-GPS-705J 20.3.3.3.1.2 (Table 20-IV), with the sign as broadcast: a
 * single-frequency user of signal x corrects the SV code phase offset t_SV by
 * subtracting T_GD and adding ISC_x (IS-GPS-200N 30.3.3.3.1.1.1,
 * IS-GPS-705J 20.3.3.3.1.2.1). The ionospheric parameters are those of the
 * single-frequency model of IS-GPS-200N 20.3.3.5.2.5, with the scale factors of
 * Table 20-X (30.3.3.3.1.2).
 */
typedef struct {
  /**
   * Satellite PRN and the signal that carried the message, for example GPS L2CM
   * or GPS L5I
   */
  sbp_gnss_signal_t sid;

  /**
   * Transmission time of the start of this message, in GPS time. The message
   * TOW count times 6 s gives the start of the next message
   * (IS-GPS-200N 30.3.3, IS-GPS-705J 20.3.3), thus t_msg is the TOW count times
   * 6 s, minus 12 s on L2C (CM) and minus 6 s on L5. Message type 30 has no
   * full week number, thus the week comes from the time of reception; a result
   * before the start of the week is in the previous week.
   */
  sbp_gps_time_sec_t t_msg;

  /**
   * Status flags of the message
   */
  u8 flags;

  /**
   * CEI data sequence propagation time (IS-GPS-200N 30.3.3.2.1.2). The week is
   * the broadcast 8-bit week number WN_OP (30.3.3.3.1.3) extended to a full
   * week number: the latest week, not after the week of t_msg, with these 8
   * LSBs. A top after t_msg shows that the broadcast data are not consistent.
   */
  sbp_gps_time_sec_t top;

  /**
   * Non-elevation-dependent accuracy index URA_NED0, -16 to 15
   * (IS-GPS-200N 30.3.3.2.4)
   */
  s8 ura_ned0;

  /**
   * Non-elevation-dependent accuracy change index URA_NED1, 0 to 7
   * (IS-GPS-200N 30.3.3.2.4)
   */
  u8 ura_ned1;

  /**
   * Non-elevation-dependent accuracy change rate index URA_NED2, 0 to 7
   * (IS-GPS-200N 30.3.3.2.4)
   */
  u8 ura_ned2;

  /**
   * Clock data reference time (IS-GPS-200N 30.3.3.2.1.1). The week puts toc
   * within half a week of t_msg.
   */
  sbp_gps_time_sec_t toc;

  /**
   * SV clock bias correction coefficient. This field is a double because the
   * 26-bit broadcast value does not fit in a float. [s]
   */
  double af0;

  /**
   * SV clock drift correction coefficient [s/s]
   */
  float af1;

  /**
   * SV clock drift rate correction coefficient [s/s^2]
   */
  float af2;

  /**
   * Group delay differential T_GD between L1 P(Y) and L2 P(Y) [s]
   */
  float tgd;

  /**
   * Inter-signal correction between L1 P(Y) and L1 C/A [s]
   */
  float isc_l1ca;

  /**
   * Inter-signal correction between L1 P(Y) and L2C [s]
   */
  float isc_l2c;

  /**
   * Inter-signal correction between L1 P(Y) and L5 I5 [s]
   */
  float isc_l5i5;

  /**
   * Inter-signal correction between L1 P(Y) and L5 Q5 [s]
   */
  float isc_l5q5;

  /**
   * Validity of the group delay fields. A bit is 1 when the decoder decoded the
   * field and the value is usable. IS-GPS-200N and IS-GPS-705J define no
   * broadcast value that marks a group delay as not available, and a broadcast
   * 0 is a valid value: block IIR-M satellites, which have no L5 signal,
   * broadcast 0 for ISC_L5I5 and ISC_L5Q5. Earlier revisions of these ICDs
   * defined the bit string 1000000000000 as a group delay value that is not
   * available. A decoder clears the bit of a field that holds this bit string.
   * When a bit is 0, the field is 0.
   */
  u8 gd_valid;

  /**
   * Ionospheric parameter alpha_0 [s]
   */
  float alpha0;

  /**
   * Ionospheric parameter alpha_1 [s/semi-circle]
   */
  float alpha1;

  /**
   * Ionospheric parameter alpha_2 [s/(semi-circle)^2]
   */
  float alpha2;

  /**
   * Ionospheric parameter alpha_3 [s/(semi-circle)^3]
   */
  float alpha3;

  /**
   * Ionospheric parameter beta_0 [s]
   */
  float beta0;

  /**
   * Ionospheric parameter beta_1 [s/semi-circle]
   */
  float beta1;

  /**
   * Ionospheric parameter beta_2 [s/(semi-circle)^2]
   */
  float beta2;

  /**
   * Ionospheric parameter beta_3 [s/(semi-circle)^3]
   */
  float beta3;
} sbp_msg_gps_cnav_mt30_t;

/**
 * Get encoded size of an instance of sbp_msg_gps_cnav_mt30_t
 *
 * @param msg sbp_msg_gps_cnav_mt30_t instance
 * @return Length of on-wire representation
 */
static inline size_t sbp_msg_gps_cnav_mt30_encoded_len(
    const sbp_msg_gps_cnav_mt30_t *msg) {
  (void)msg;
  return SBP_MSG_GPS_CNAV_MT30_ENCODED_LEN;
}

/**
 * Encode an instance of sbp_msg_gps_cnav_mt30_t to wire representation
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
 * @param msg Instance of sbp_msg_gps_cnav_mt30_t to encode
 * @return SBP_OK on success, or other libsbp error code
 */
SBP_EXPORT s8 sbp_msg_gps_cnav_mt30_encode(uint8_t *buf, uint8_t len,
                                           uint8_t *n_written,
                                           const sbp_msg_gps_cnav_mt30_t *msg);

/**
 * Decode an instance of sbp_msg_gps_cnav_mt30_t from wire representation
 *
 * This function decodes the wire representation of a sbp_msg_gps_cnav_mt30_t
 * message to the given instance. The caller must specify the length of the
 * buffer in the \p len parameter. If non-null the number of bytes read from the
 * buffer will be returned in \p n_read.
 *
 * @param buf Wire representation of the sbp_msg_gps_cnav_mt30_t instance
 * @param len Length of \p buf
 * @param n_read If not null, on success will be set to the number of bytes read
 * from \p buf
 * @param msg Destination
 * @return SBP_OK on success, or other libsbp error code
 */
SBP_EXPORT s8 sbp_msg_gps_cnav_mt30_decode(const uint8_t *buf, uint8_t len,
                                           uint8_t *n_read,
                                           sbp_msg_gps_cnav_mt30_t *msg);
/**
 * Send an instance of sbp_msg_gps_cnav_mt30_t with the given write function
 *
 * An equivalent of #sbp_message_send which operates specifically on
 * sbp_msg_gps_cnav_mt30_t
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
SBP_EXPORT s8 sbp_msg_gps_cnav_mt30_send(sbp_state_t *s, u16 sender_id,
                                         const sbp_msg_gps_cnav_mt30_t *msg,
                                         sbp_write_fn_t write);

/**
 * Compare two instances of sbp_msg_gps_cnav_mt30_t
 *
 * The two instances will be compared and a value returned consistent with the
 * return codes of comparison functions from the C standard library
 *
 * 0 will be returned if \p a and \p b are considered equal
 * A value less than 0 will be returned if \p a is considered to be less than \p
 * b A value greater than 0 will be returned if \p b is considered to be greater
 * than \p b
 *
 * @param a sbp_msg_gps_cnav_mt30_t instance
 * @param b sbp_msg_gps_cnav_mt30_t instance
 * @return 0, <0, >0
 */
SBP_EXPORT int sbp_msg_gps_cnav_mt30_cmp(const sbp_msg_gps_cnav_mt30_t *a,
                                         const sbp_msg_gps_cnav_mt30_t *b);

#ifdef __cplusplus
}

static inline bool operator==(const sbp_msg_gps_cnav_mt30_t &lhs,
                              const sbp_msg_gps_cnav_mt30_t &rhs) {
  return sbp_msg_gps_cnav_mt30_cmp(&lhs, &rhs) == 0;
}

static inline bool operator!=(const sbp_msg_gps_cnav_mt30_t &lhs,
                              const sbp_msg_gps_cnav_mt30_t &rhs) {
  return sbp_msg_gps_cnav_mt30_cmp(&lhs, &rhs) != 0;
}

static inline bool operator<(const sbp_msg_gps_cnav_mt30_t &lhs,
                             const sbp_msg_gps_cnav_mt30_t &rhs) {
  return sbp_msg_gps_cnav_mt30_cmp(&lhs, &rhs) < 0;
}

static inline bool operator<=(const sbp_msg_gps_cnav_mt30_t &lhs,
                              const sbp_msg_gps_cnav_mt30_t &rhs) {
  return sbp_msg_gps_cnav_mt30_cmp(&lhs, &rhs) <= 0;
}

static inline bool operator>(const sbp_msg_gps_cnav_mt30_t &lhs,
                             const sbp_msg_gps_cnav_mt30_t &rhs) {
  return sbp_msg_gps_cnav_mt30_cmp(&lhs, &rhs) > 0;
}

static inline bool operator>=(const sbp_msg_gps_cnav_mt30_t &lhs,
                              const sbp_msg_gps_cnav_mt30_t &rhs) {
  return sbp_msg_gps_cnav_mt30_cmp(&lhs, &rhs) >= 0;
}

#endif  // ifdef __cplusplus

#endif /* LIBSBP_OBSERVATION_MSG_GPS_CNAV_MT30_H */
