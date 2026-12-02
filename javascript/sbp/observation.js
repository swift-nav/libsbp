/**
 * Copyright (C) 2015-2021 Swift Navigation Inc.
 * Contact: https://support.swiftnav.com
 * This source is subject to the license found in the file 'LICENSE' which must
 * be distributed together with this source. All other rights reserved.
 *
 * THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
 * EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
 * WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.
 */

/**********************
 * Automatically generated from spec/yaml/swiftnav/sbp/observation.yaml with generate.py.
 * Don't edit this by hand!
 **********************
 * Package description:
 *
 * Satellite observation messages from the device. The SBP sender ID of 0 indicates
 * remote observations from a GNSS base station, correction network, or Skylark,
 * Swift's cloud GNSS correction product.
***********************/

let SBP = require('./sbp');
let Parser = require('./parser');
let Int64 = require('node-int64');
let UInt64 = require('cuint').UINT64;
let CarrierPhase = require("./gnss").CarrierPhase;
let GnssSignal = require("./gnss").GnssSignal;
let GnssSignalDep = require("./gnss").GnssSignalDep;
let GPSTime = require("./gnss").GPSTime;
let GPSTimeDep = require("./gnss").GPSTimeDep;
let GPSTimeSec = require("./gnss").GPSTimeSec;
let SvId = require("./gnss").SvId;

/**
 * SBP class for message fragment ObservationHeader
 *
 * Header of a GNSS observation message.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field t GPSTime GNSS time of this observation
 * @field n_obs number (unsigned 8-bit int, 1 byte) Total number of observations. First nibble is the size of the sequence (n),
 *   second nibble is the zero-indexed counter (ith packet of n)
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let ObservationHeader = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "ObservationHeader";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
ObservationHeader.prototype = Object.create(SBP.prototype);
ObservationHeader.prototype.messageType = "ObservationHeader";
ObservationHeader.prototype.constructor = ObservationHeader;
ObservationHeader.prototype.parser = new Parser()
  .endianess('little')
  .nest('t', { type: GPSTime.prototype.parser })
  .uint8('n_obs');
ObservationHeader.prototype.fieldSpec = [];
ObservationHeader.prototype.fieldSpec.push(['t', GPSTime.prototype.fieldSpec]);
ObservationHeader.prototype.fieldSpec.push(['n_obs', 'writeUInt8', 1]);

/**
 * SBP class for message fragment Doppler
 *
 * Doppler measurement in Hz represented as a 24-bit fixed point number with Q16.8
 * layout, i.e. 16-bits of whole doppler and 8-bits of fractional doppler. This
 * doppler is defined as positive for approaching satellites.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field i number (signed 16-bit int, 2 bytes) Doppler whole Hz
 * @field f number (unsigned 8-bit int, 1 byte) Doppler fractional part
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let Doppler = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "Doppler";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
Doppler.prototype = Object.create(SBP.prototype);
Doppler.prototype.messageType = "Doppler";
Doppler.prototype.constructor = Doppler;
Doppler.prototype.parser = new Parser()
  .endianess('little')
  .int16('i')
  .uint8('f');
Doppler.prototype.fieldSpec = [];
Doppler.prototype.fieldSpec.push(['i', 'writeInt16LE', 2]);
Doppler.prototype.fieldSpec.push(['f', 'writeUInt8', 1]);

/**
 * SBP class for message fragment PackedObsContent
 *
 * Pseudorange and carrier phase observation for a satellite being tracked. The
 * observations are interoperable with 3rd party receivers and conform with typical
 * RTCM 3.1 message GPS/GLO observations.  Carrier phase observations are not
 * guaranteed to be aligned to the RINEX 3 or RTCM 3.3 MSM reference signal and no
 * 1/4 cycle adjustments are currently performed.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field P number (unsigned 32-bit int, 4 bytes) Pseudorange observation
 * @field L CarrierPhase Carrier phase observation with typical sign convention.
 * @field D Doppler Doppler observation with typical sign convention.
 * @field cn0 number (unsigned 8-bit int, 1 byte) Carrier-to-Noise density.  Zero implies invalid cn0.
 * @field lock number (unsigned 8-bit int, 1 byte) Lock timer. This value gives an indication of the time for which a signal has
 *   maintained continuous phase lock. Whenever a signal has lost and regained lock,
 *   this value is reset to zero. It is encoded according to DF402 from the RTCM
 *   10403.2 Amendment 2 specification.  Valid values range from 0 to 15 and the most
 *   significant nibble is reserved for future use.
 * @field flags number (unsigned 8-bit int, 1 byte) Measurement status flags. A bit field of flags providing the status of this
 *   observation.  If this field is 0 it means only the Cn0 estimate for the signal
 *   is valid.
 * @field sid GnssSignal GNSS signal identifier (16 bit)
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let PackedObsContent = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "PackedObsContent";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
PackedObsContent.prototype = Object.create(SBP.prototype);
PackedObsContent.prototype.messageType = "PackedObsContent";
PackedObsContent.prototype.constructor = PackedObsContent;
PackedObsContent.prototype.parser = new Parser()
  .endianess('little')
  .uint32('P')
  .nest('L', { type: CarrierPhase.prototype.parser })
  .nest('D', { type: Doppler.prototype.parser })
  .uint8('cn0')
  .uint8('lock')
  .uint8('flags')
  .nest('sid', { type: GnssSignal.prototype.parser });
PackedObsContent.prototype.fieldSpec = [];
PackedObsContent.prototype.fieldSpec.push(['P', 'writeUInt32LE', 4]);
PackedObsContent.prototype.fieldSpec.push(['L', CarrierPhase.prototype.fieldSpec]);
PackedObsContent.prototype.fieldSpec.push(['D', Doppler.prototype.fieldSpec]);
PackedObsContent.prototype.fieldSpec.push(['cn0', 'writeUInt8', 1]);
PackedObsContent.prototype.fieldSpec.push(['lock', 'writeUInt8', 1]);
PackedObsContent.prototype.fieldSpec.push(['flags', 'writeUInt8', 1]);
PackedObsContent.prototype.fieldSpec.push(['sid', GnssSignal.prototype.fieldSpec]);

/**
 * SBP class for message fragment PackedOsrContent
 *
 * Pseudorange and carrier phase network corrections for a satellite signal.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field P number (unsigned 32-bit int, 4 bytes) Pseudorange observation
 * @field L CarrierPhase Carrier phase observation with typical sign convention.
 * @field lock number (unsigned 8-bit int, 1 byte) Lock timer. This value gives an indication of the time for which a signal has
 *   maintained continuous phase lock. Whenever a signal has lost and regained lock,
 *   this value is reset to zero. It is encoded according to DF402 from the RTCM
 *   10403.2 Amendment 2 specification.  Valid values range from 0 to 15 and the most
 *   significant nibble is reserved for future use.
 * @field flags number (unsigned 8-bit int, 1 byte) Correction flags.
 * @field sid GnssSignal GNSS signal identifier (16 bit)
 * @field iono_std number (unsigned 16-bit int, 2 bytes) Slant ionospheric correction standard deviation
 * @field tropo_std number (unsigned 16-bit int, 2 bytes) Slant tropospheric correction standard deviation
 * @field range_std number (unsigned 16-bit int, 2 bytes) Orbit/clock/bias correction projected on range standard deviation
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let PackedOsrContent = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "PackedOsrContent";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
PackedOsrContent.prototype = Object.create(SBP.prototype);
PackedOsrContent.prototype.messageType = "PackedOsrContent";
PackedOsrContent.prototype.constructor = PackedOsrContent;
PackedOsrContent.prototype.parser = new Parser()
  .endianess('little')
  .uint32('P')
  .nest('L', { type: CarrierPhase.prototype.parser })
  .uint8('lock')
  .uint8('flags')
  .nest('sid', { type: GnssSignal.prototype.parser })
  .uint16('iono_std')
  .uint16('tropo_std')
  .uint16('range_std');
PackedOsrContent.prototype.fieldSpec = [];
PackedOsrContent.prototype.fieldSpec.push(['P', 'writeUInt32LE', 4]);
PackedOsrContent.prototype.fieldSpec.push(['L', CarrierPhase.prototype.fieldSpec]);
PackedOsrContent.prototype.fieldSpec.push(['lock', 'writeUInt8', 1]);
PackedOsrContent.prototype.fieldSpec.push(['flags', 'writeUInt8', 1]);
PackedOsrContent.prototype.fieldSpec.push(['sid', GnssSignal.prototype.fieldSpec]);
PackedOsrContent.prototype.fieldSpec.push(['iono_std', 'writeUInt16LE', 2]);
PackedOsrContent.prototype.fieldSpec.push(['tropo_std', 'writeUInt16LE', 2]);
PackedOsrContent.prototype.fieldSpec.push(['range_std', 'writeUInt16LE', 2]);

/**
 * SBP class for message MSG_OBS (0x004A).
 *
 * The GPS observations message reports all the raw pseudorange and carrier phase
 * observations for the satellites being tracked by the device. Carrier phase
 * observation here is represented as a 40-bit fixed point number with Q32.8 layout
 * (i.e. 32-bits of whole cycles and 8-bits of fractional cycles). The observations
 * are be interoperable with 3rd party receivers and conform with typical RTCMv3
 * GNSS observations.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field header ObservationHeader Header of a GPS observation message
 * @field obs array Pseudorange and carrier phase observation for a satellite being tracked.
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgObs = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_OBS";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgObs.prototype = Object.create(SBP.prototype);
MsgObs.prototype.messageType = "MSG_OBS";
MsgObs.prototype.msg_type = 0x004A;
MsgObs.prototype.constructor = MsgObs;
MsgObs.prototype.parser = new Parser()
  .endianess('little')
  .nest('header', { type: ObservationHeader.prototype.parser })
  .array('obs', { type: PackedObsContent.prototype.parser, readUntil: 'eof' });
MsgObs.prototype.fieldSpec = [];
MsgObs.prototype.fieldSpec.push(['header', ObservationHeader.prototype.fieldSpec]);
MsgObs.prototype.fieldSpec.push(['obs', 'array', PackedObsContent.prototype.fieldSpec, function () { return this.fields.array.length; }, null]);

/**
 * SBP class for message MSG_BASE_POS_LLH (0x0044).
 *
 * The base station position message is the position reported by the base station
 * itself. It is used for pseudo-absolute RTK positioning, and is required to be a
 * high-accuracy surveyed location of the base station. Any error here will result
 * in an error in the pseudo-absolute position output.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field lat number (float, 8 bytes) Latitude
 * @field lon number (float, 8 bytes) Longitude
 * @field height number (float, 8 bytes) Height
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgBasePosLlh = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_BASE_POS_LLH";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgBasePosLlh.prototype = Object.create(SBP.prototype);
MsgBasePosLlh.prototype.messageType = "MSG_BASE_POS_LLH";
MsgBasePosLlh.prototype.msg_type = 0x0044;
MsgBasePosLlh.prototype.constructor = MsgBasePosLlh;
MsgBasePosLlh.prototype.parser = new Parser()
  .endianess('little')
  .doublele('lat')
  .doublele('lon')
  .doublele('height');
MsgBasePosLlh.prototype.fieldSpec = [];
MsgBasePosLlh.prototype.fieldSpec.push(['lat', 'writeDoubleLE', 8]);
MsgBasePosLlh.prototype.fieldSpec.push(['lon', 'writeDoubleLE', 8]);
MsgBasePosLlh.prototype.fieldSpec.push(['height', 'writeDoubleLE', 8]);

/**
 * SBP class for message MSG_BASE_POS_ECEF (0x0048).
 *
 * The base station position message is the position reported by the base station
 * itself in absolute Earth Centered Earth Fixed coordinates. It is used for
 * pseudo-absolute RTK positioning, and is required to be a high-accuracy surveyed
 * location of the base station. Any error here will result in an error in the
 * pseudo-absolute position output.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field x number (float, 8 bytes) ECEF X coordinate
 * @field y number (float, 8 bytes) ECEF Y coordinate
 * @field z number (float, 8 bytes) ECEF Z coordinate
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgBasePosEcef = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_BASE_POS_ECEF";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgBasePosEcef.prototype = Object.create(SBP.prototype);
MsgBasePosEcef.prototype.messageType = "MSG_BASE_POS_ECEF";
MsgBasePosEcef.prototype.msg_type = 0x0048;
MsgBasePosEcef.prototype.constructor = MsgBasePosEcef;
MsgBasePosEcef.prototype.parser = new Parser()
  .endianess('little')
  .doublele('x')
  .doublele('y')
  .doublele('z');
MsgBasePosEcef.prototype.fieldSpec = [];
MsgBasePosEcef.prototype.fieldSpec.push(['x', 'writeDoubleLE', 8]);
MsgBasePosEcef.prototype.fieldSpec.push(['y', 'writeDoubleLE', 8]);
MsgBasePosEcef.prototype.fieldSpec.push(['z', 'writeDoubleLE', 8]);

/**
 * SBP class for message fragment EphemerisCommonContent
 *
 
 * Fields in the SBP payload (`sbp.payload`):
 * @field sid GnssSignal GNSS signal identifier (16 bit)
 * @field toe GPSTimeSec Time of Ephemerides
 * @field ura number (float, 4 bytes) User Range Accuracy
 * @field fit_interval number (unsigned 32-bit int, 4 bytes) Curve fit interval
 * @field valid number (unsigned 8-bit int, 1 byte) Status of ephemeris, 1 = valid, 0 = invalid
 * @field health_bits number (unsigned 8-bit int, 1 byte) Satellite health status. GPS: ICD-GPS-200, chapter 20.3.3.3.1.4 SBAS: 0 = valid,
 *   non-zero = invalid GLO: 0 = valid, non-zero = invalid
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let EphemerisCommonContent = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "EphemerisCommonContent";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
EphemerisCommonContent.prototype = Object.create(SBP.prototype);
EphemerisCommonContent.prototype.messageType = "EphemerisCommonContent";
EphemerisCommonContent.prototype.constructor = EphemerisCommonContent;
EphemerisCommonContent.prototype.parser = new Parser()
  .endianess('little')
  .nest('sid', { type: GnssSignal.prototype.parser })
  .nest('toe', { type: GPSTimeSec.prototype.parser })
  .floatle('ura')
  .uint32('fit_interval')
  .uint8('valid')
  .uint8('health_bits');
EphemerisCommonContent.prototype.fieldSpec = [];
EphemerisCommonContent.prototype.fieldSpec.push(['sid', GnssSignal.prototype.fieldSpec]);
EphemerisCommonContent.prototype.fieldSpec.push(['toe', GPSTimeSec.prototype.fieldSpec]);
EphemerisCommonContent.prototype.fieldSpec.push(['ura', 'writeFloatLE', 4]);
EphemerisCommonContent.prototype.fieldSpec.push(['fit_interval', 'writeUInt32LE', 4]);
EphemerisCommonContent.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
EphemerisCommonContent.prototype.fieldSpec.push(['health_bits', 'writeUInt8', 1]);

/**
 * SBP class for message fragment EphemerisCommonContentDepB
 *
 
 * Fields in the SBP payload (`sbp.payload`):
 * @field sid GnssSignal GNSS signal identifier (16 bit)
 * @field toe GPSTimeSec Time of Ephemerides
 * @field ura number (float, 8 bytes) User Range Accuracy
 * @field fit_interval number (unsigned 32-bit int, 4 bytes) Curve fit interval
 * @field valid number (unsigned 8-bit int, 1 byte) Status of ephemeris, 1 = valid, 0 = invalid
 * @field health_bits number (unsigned 8-bit int, 1 byte) Satellite health status. GPS: ICD-GPS-200, chapter 20.3.3.3.1.4 Others: 0 =
 *   valid, non-zero = invalid
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let EphemerisCommonContentDepB = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "EphemerisCommonContentDepB";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
EphemerisCommonContentDepB.prototype = Object.create(SBP.prototype);
EphemerisCommonContentDepB.prototype.messageType = "EphemerisCommonContentDepB";
EphemerisCommonContentDepB.prototype.constructor = EphemerisCommonContentDepB;
EphemerisCommonContentDepB.prototype.parser = new Parser()
  .endianess('little')
  .nest('sid', { type: GnssSignal.prototype.parser })
  .nest('toe', { type: GPSTimeSec.prototype.parser })
  .doublele('ura')
  .uint32('fit_interval')
  .uint8('valid')
  .uint8('health_bits');
EphemerisCommonContentDepB.prototype.fieldSpec = [];
EphemerisCommonContentDepB.prototype.fieldSpec.push(['sid', GnssSignal.prototype.fieldSpec]);
EphemerisCommonContentDepB.prototype.fieldSpec.push(['toe', GPSTimeSec.prototype.fieldSpec]);
EphemerisCommonContentDepB.prototype.fieldSpec.push(['ura', 'writeDoubleLE', 8]);
EphemerisCommonContentDepB.prototype.fieldSpec.push(['fit_interval', 'writeUInt32LE', 4]);
EphemerisCommonContentDepB.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
EphemerisCommonContentDepB.prototype.fieldSpec.push(['health_bits', 'writeUInt8', 1]);

/**
 * SBP class for message fragment EphemerisCommonContentDepA
 *
 
 * Fields in the SBP payload (`sbp.payload`):
 * @field sid GnssSignalDep GNSS signal identifier
 * @field toe GPSTimeDep Time of Ephemerides
 * @field ura number (float, 8 bytes) User Range Accuracy
 * @field fit_interval number (unsigned 32-bit int, 4 bytes) Curve fit interval
 * @field valid number (unsigned 8-bit int, 1 byte) Status of ephemeris, 1 = valid, 0 = invalid
 * @field health_bits number (unsigned 8-bit int, 1 byte) Satellite health status. GPS: ICD-GPS-200, chapter 20.3.3.3.1.4 SBAS: 0 = valid,
 *   non-zero = invalid GLO: 0 = valid, non-zero = invalid
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let EphemerisCommonContentDepA = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "EphemerisCommonContentDepA";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
EphemerisCommonContentDepA.prototype = Object.create(SBP.prototype);
EphemerisCommonContentDepA.prototype.messageType = "EphemerisCommonContentDepA";
EphemerisCommonContentDepA.prototype.constructor = EphemerisCommonContentDepA;
EphemerisCommonContentDepA.prototype.parser = new Parser()
  .endianess('little')
  .nest('sid', { type: GnssSignalDep.prototype.parser })
  .nest('toe', { type: GPSTimeDep.prototype.parser })
  .doublele('ura')
  .uint32('fit_interval')
  .uint8('valid')
  .uint8('health_bits');
EphemerisCommonContentDepA.prototype.fieldSpec = [];
EphemerisCommonContentDepA.prototype.fieldSpec.push(['sid', GnssSignalDep.prototype.fieldSpec]);
EphemerisCommonContentDepA.prototype.fieldSpec.push(['toe', GPSTimeDep.prototype.fieldSpec]);
EphemerisCommonContentDepA.prototype.fieldSpec.push(['ura', 'writeDoubleLE', 8]);
EphemerisCommonContentDepA.prototype.fieldSpec.push(['fit_interval', 'writeUInt32LE', 4]);
EphemerisCommonContentDepA.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
EphemerisCommonContentDepA.prototype.fieldSpec.push(['health_bits', 'writeUInt8', 1]);

/**
 * SBP class for message MSG_EPHEMERIS_GPS_DEP_E (0x0081).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContentDepA Values common for all ephemeris types
 * @field tgd number (float, 8 bytes) Group delay differential between L1 and L2
 * @field c_rs number (float, 8 bytes) Amplitude of the sine harmonic correction term to the orbit radius
 * @field c_rc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the orbit radius
 * @field c_uc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the argument of latitude
 * @field c_us number (float, 8 bytes) Amplitude of the sine harmonic correction term to the argument of latitude
 * @field c_ic number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the angle of inclination
 * @field c_is number (float, 8 bytes) Amplitude of the sine harmonic correction term to the angle of inclination
 * @field dn number (float, 8 bytes) Mean motion difference
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field inc_dot number (float, 8 bytes) Inclination first derivative
 * @field af0 number (float, 8 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 8 bytes) Polynomial clock correction coefficient (clock drift)
 * @field af2 number (float, 8 bytes) Polynomial clock correction coefficient (rate of clock drift)
 * @field toc GPSTimeDep Clock reference
 * @field iode number (unsigned 8-bit int, 1 byte) Issue of ephemeris data
 * @field iodc number (unsigned 16-bit int, 2 bytes) Issue of clock data
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisGpsDepE = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_GPS_DEP_E";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisGpsDepE.prototype = Object.create(SBP.prototype);
MsgEphemerisGpsDepE.prototype.messageType = "MSG_EPHEMERIS_GPS_DEP_E";
MsgEphemerisGpsDepE.prototype.msg_type = 0x0081;
MsgEphemerisGpsDepE.prototype.constructor = MsgEphemerisGpsDepE;
MsgEphemerisGpsDepE.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContentDepA.prototype.parser })
  .doublele('tgd')
  .doublele('c_rs')
  .doublele('c_rc')
  .doublele('c_uc')
  .doublele('c_us')
  .doublele('c_ic')
  .doublele('c_is')
  .doublele('dn')
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('inc_dot')
  .doublele('af0')
  .doublele('af1')
  .doublele('af2')
  .nest('toc', { type: GPSTimeDep.prototype.parser })
  .uint8('iode')
  .uint16('iodc');
MsgEphemerisGpsDepE.prototype.fieldSpec = [];
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['common', EphemerisCommonContentDepA.prototype.fieldSpec]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['tgd', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['c_rs', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['c_rc', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['c_uc', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['c_us', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['c_ic', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['c_is', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['dn', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['inc_dot', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['af1', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['af2', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['toc', GPSTimeDep.prototype.fieldSpec]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['iode', 'writeUInt8', 1]);
MsgEphemerisGpsDepE.prototype.fieldSpec.push(['iodc', 'writeUInt16LE', 2]);

/**
 * SBP class for message MSG_EPHEMERIS_GPS_DEP_F (0x0086).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContentDepB Values common for all ephemeris types
 * @field tgd number (float, 8 bytes) Group delay differential between L1 and L2
 * @field c_rs number (float, 8 bytes) Amplitude of the sine harmonic correction term to the orbit radius
 * @field c_rc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the orbit radius
 * @field c_uc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the argument of latitude
 * @field c_us number (float, 8 bytes) Amplitude of the sine harmonic correction term to the argument of latitude
 * @field c_ic number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the angle of inclination
 * @field c_is number (float, 8 bytes) Amplitude of the sine harmonic correction term to the angle of inclination
 * @field dn number (float, 8 bytes) Mean motion difference
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field inc_dot number (float, 8 bytes) Inclination first derivative
 * @field af0 number (float, 8 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 8 bytes) Polynomial clock correction coefficient (clock drift)
 * @field af2 number (float, 8 bytes) Polynomial clock correction coefficient (rate of clock drift)
 * @field toc GPSTimeSec Clock reference
 * @field iode number (unsigned 8-bit int, 1 byte) Issue of ephemeris data
 * @field iodc number (unsigned 16-bit int, 2 bytes) Issue of clock data
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisGpsDepF = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_GPS_DEP_F";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisGpsDepF.prototype = Object.create(SBP.prototype);
MsgEphemerisGpsDepF.prototype.messageType = "MSG_EPHEMERIS_GPS_DEP_F";
MsgEphemerisGpsDepF.prototype.msg_type = 0x0086;
MsgEphemerisGpsDepF.prototype.constructor = MsgEphemerisGpsDepF;
MsgEphemerisGpsDepF.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContentDepB.prototype.parser })
  .doublele('tgd')
  .doublele('c_rs')
  .doublele('c_rc')
  .doublele('c_uc')
  .doublele('c_us')
  .doublele('c_ic')
  .doublele('c_is')
  .doublele('dn')
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('inc_dot')
  .doublele('af0')
  .doublele('af1')
  .doublele('af2')
  .nest('toc', { type: GPSTimeSec.prototype.parser })
  .uint8('iode')
  .uint16('iodc');
MsgEphemerisGpsDepF.prototype.fieldSpec = [];
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['common', EphemerisCommonContentDepB.prototype.fieldSpec]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['tgd', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['c_rs', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['c_rc', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['c_uc', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['c_us', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['c_ic', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['c_is', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['dn', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['inc_dot', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['af1', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['af2', 'writeDoubleLE', 8]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['toc', GPSTimeSec.prototype.fieldSpec]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['iode', 'writeUInt8', 1]);
MsgEphemerisGpsDepF.prototype.fieldSpec.push(['iodc', 'writeUInt16LE', 2]);

/**
 * SBP class for message MSG_EPHEMERIS_GPS (0x008A).
 *
 * The ephemeris message returns a set of satellite orbit parameters that is used
 * to calculate GPS satellite position, velocity, and clock offset. Please see the
 * Navstar GPS Space Segment/Navigation user interfaces (ICD-GPS-200, Table 20-III)
 * for more details.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContent Values common for all ephemeris types
 * @field tgd number (float, 4 bytes) Group delay differential between L1 and L2
 * @field c_rs number (float, 4 bytes) Amplitude of the sine harmonic correction term to the orbit radius
 * @field c_rc number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the orbit radius
 * @field c_uc number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the argument of latitude
 * @field c_us number (float, 4 bytes) Amplitude of the sine harmonic correction term to the argument of latitude
 * @field c_ic number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the angle of inclination
 * @field c_is number (float, 4 bytes) Amplitude of the sine harmonic correction term to the angle of inclination
 * @field dn number (float, 8 bytes) Mean motion difference
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field inc_dot number (float, 8 bytes) Inclination first derivative
 * @field af0 number (float, 4 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 4 bytes) Polynomial clock correction coefficient (clock drift)
 * @field af2 number (float, 4 bytes) Polynomial clock correction coefficient (rate of clock drift)
 * @field toc GPSTimeSec Clock reference
 * @field iode number (unsigned 8-bit int, 1 byte) Issue of ephemeris data
 * @field iodc number (unsigned 16-bit int, 2 bytes) Issue of clock data
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisGps = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_GPS";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisGps.prototype = Object.create(SBP.prototype);
MsgEphemerisGps.prototype.messageType = "MSG_EPHEMERIS_GPS";
MsgEphemerisGps.prototype.msg_type = 0x008A;
MsgEphemerisGps.prototype.constructor = MsgEphemerisGps;
MsgEphemerisGps.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContent.prototype.parser })
  .floatle('tgd')
  .floatle('c_rs')
  .floatle('c_rc')
  .floatle('c_uc')
  .floatle('c_us')
  .floatle('c_ic')
  .floatle('c_is')
  .doublele('dn')
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('inc_dot')
  .floatle('af0')
  .floatle('af1')
  .floatle('af2')
  .nest('toc', { type: GPSTimeSec.prototype.parser })
  .uint8('iode')
  .uint16('iodc');
MsgEphemerisGps.prototype.fieldSpec = [];
MsgEphemerisGps.prototype.fieldSpec.push(['common', EphemerisCommonContent.prototype.fieldSpec]);
MsgEphemerisGps.prototype.fieldSpec.push(['tgd', 'writeFloatLE', 4]);
MsgEphemerisGps.prototype.fieldSpec.push(['c_rs', 'writeFloatLE', 4]);
MsgEphemerisGps.prototype.fieldSpec.push(['c_rc', 'writeFloatLE', 4]);
MsgEphemerisGps.prototype.fieldSpec.push(['c_uc', 'writeFloatLE', 4]);
MsgEphemerisGps.prototype.fieldSpec.push(['c_us', 'writeFloatLE', 4]);
MsgEphemerisGps.prototype.fieldSpec.push(['c_ic', 'writeFloatLE', 4]);
MsgEphemerisGps.prototype.fieldSpec.push(['c_is', 'writeFloatLE', 4]);
MsgEphemerisGps.prototype.fieldSpec.push(['dn', 'writeDoubleLE', 8]);
MsgEphemerisGps.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgEphemerisGps.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgEphemerisGps.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgEphemerisGps.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgEphemerisGps.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgEphemerisGps.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgEphemerisGps.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgEphemerisGps.prototype.fieldSpec.push(['inc_dot', 'writeDoubleLE', 8]);
MsgEphemerisGps.prototype.fieldSpec.push(['af0', 'writeFloatLE', 4]);
MsgEphemerisGps.prototype.fieldSpec.push(['af1', 'writeFloatLE', 4]);
MsgEphemerisGps.prototype.fieldSpec.push(['af2', 'writeFloatLE', 4]);
MsgEphemerisGps.prototype.fieldSpec.push(['toc', GPSTimeSec.prototype.fieldSpec]);
MsgEphemerisGps.prototype.fieldSpec.push(['iode', 'writeUInt8', 1]);
MsgEphemerisGps.prototype.fieldSpec.push(['iodc', 'writeUInt16LE', 2]);

/**
 * SBP class for message MSG_EPHEMERIS_QZSS (0x008E).
 *
 * The ephemeris message returns a set of satellite orbit parameters that is used
 * to calculate QZSS satellite position, velocity, and clock offset.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContent Values common for all ephemeris types
 * @field tgd number (float, 4 bytes) Group delay differential between L1 and L2
 * @field c_rs number (float, 4 bytes) Amplitude of the sine harmonic correction term to the orbit radius
 * @field c_rc number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the orbit radius
 * @field c_uc number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the argument of latitude
 * @field c_us number (float, 4 bytes) Amplitude of the sine harmonic correction term to the argument of latitude
 * @field c_ic number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the angle of inclination
 * @field c_is number (float, 4 bytes) Amplitude of the sine harmonic correction term to the angle of inclination
 * @field dn number (float, 8 bytes) Mean motion difference
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field inc_dot number (float, 8 bytes) Inclination first derivative
 * @field af0 number (float, 4 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 4 bytes) Polynomial clock correction coefficient (clock drift)
 * @field af2 number (float, 4 bytes) Polynomial clock correction coefficient (rate of clock drift)
 * @field toc GPSTimeSec Clock reference
 * @field iode number (unsigned 8-bit int, 1 byte) Issue of ephemeris data
 * @field iodc number (unsigned 16-bit int, 2 bytes) Issue of clock data
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisQzss = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_QZSS";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisQzss.prototype = Object.create(SBP.prototype);
MsgEphemerisQzss.prototype.messageType = "MSG_EPHEMERIS_QZSS";
MsgEphemerisQzss.prototype.msg_type = 0x008E;
MsgEphemerisQzss.prototype.constructor = MsgEphemerisQzss;
MsgEphemerisQzss.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContent.prototype.parser })
  .floatle('tgd')
  .floatle('c_rs')
  .floatle('c_rc')
  .floatle('c_uc')
  .floatle('c_us')
  .floatle('c_ic')
  .floatle('c_is')
  .doublele('dn')
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('inc_dot')
  .floatle('af0')
  .floatle('af1')
  .floatle('af2')
  .nest('toc', { type: GPSTimeSec.prototype.parser })
  .uint8('iode')
  .uint16('iodc');
MsgEphemerisQzss.prototype.fieldSpec = [];
MsgEphemerisQzss.prototype.fieldSpec.push(['common', EphemerisCommonContent.prototype.fieldSpec]);
MsgEphemerisQzss.prototype.fieldSpec.push(['tgd', 'writeFloatLE', 4]);
MsgEphemerisQzss.prototype.fieldSpec.push(['c_rs', 'writeFloatLE', 4]);
MsgEphemerisQzss.prototype.fieldSpec.push(['c_rc', 'writeFloatLE', 4]);
MsgEphemerisQzss.prototype.fieldSpec.push(['c_uc', 'writeFloatLE', 4]);
MsgEphemerisQzss.prototype.fieldSpec.push(['c_us', 'writeFloatLE', 4]);
MsgEphemerisQzss.prototype.fieldSpec.push(['c_ic', 'writeFloatLE', 4]);
MsgEphemerisQzss.prototype.fieldSpec.push(['c_is', 'writeFloatLE', 4]);
MsgEphemerisQzss.prototype.fieldSpec.push(['dn', 'writeDoubleLE', 8]);
MsgEphemerisQzss.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgEphemerisQzss.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgEphemerisQzss.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgEphemerisQzss.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgEphemerisQzss.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgEphemerisQzss.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgEphemerisQzss.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgEphemerisQzss.prototype.fieldSpec.push(['inc_dot', 'writeDoubleLE', 8]);
MsgEphemerisQzss.prototype.fieldSpec.push(['af0', 'writeFloatLE', 4]);
MsgEphemerisQzss.prototype.fieldSpec.push(['af1', 'writeFloatLE', 4]);
MsgEphemerisQzss.prototype.fieldSpec.push(['af2', 'writeFloatLE', 4]);
MsgEphemerisQzss.prototype.fieldSpec.push(['toc', GPSTimeSec.prototype.fieldSpec]);
MsgEphemerisQzss.prototype.fieldSpec.push(['iode', 'writeUInt8', 1]);
MsgEphemerisQzss.prototype.fieldSpec.push(['iodc', 'writeUInt16LE', 2]);

/**
 * SBP class for message MSG_EPHEMERIS_BDS (0x0089).
 *
 * The ephemeris message returns a set of satellite orbit parameters that is used
 * to calculate BDS satellite position, velocity, and clock offset. Please see the
 * BeiDou Navigation Satellite System SIS-ICD Version 2.1, Table 5-9 for more
 * details.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContent Values common for all ephemeris types
 * @field tgd1 number (float, 4 bytes) Group delay differential for B1
 * @field tgd2 number (float, 4 bytes) Group delay differential for B2
 * @field c_rs number (float, 4 bytes) Amplitude of the sine harmonic correction term to the orbit radius
 * @field c_rc number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the orbit radius
 * @field c_uc number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the argument of latitude
 * @field c_us number (float, 4 bytes) Amplitude of the sine harmonic correction term to the argument of latitude
 * @field c_ic number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the angle of inclination
 * @field c_is number (float, 4 bytes) Amplitude of the sine harmonic correction term to the angle of inclination
 * @field dn number (float, 8 bytes) Mean motion difference
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field inc_dot number (float, 8 bytes) Inclination first derivative
 * @field af0 number (float, 8 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 4 bytes) Polynomial clock correction coefficient (clock drift)
 * @field af2 number (float, 4 bytes) Polynomial clock correction coefficient (rate of clock drift)
 * @field toc GPSTimeSec Clock reference
 * @field iode number (unsigned 8-bit int, 1 byte) Issue of ephemeris data Calculated from the navigation data parameter t_oe per
 *   RTCM/CSNO recommendation: IODE = mod (t_oe / 720, 240)
 * @field iodc number (unsigned 16-bit int, 2 bytes) Issue of clock data Calculated from the navigation data parameter t_oe per
 *   RTCM/CSNO recommendation: IODE = mod (t_oc / 720, 240)
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisBds = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_BDS";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisBds.prototype = Object.create(SBP.prototype);
MsgEphemerisBds.prototype.messageType = "MSG_EPHEMERIS_BDS";
MsgEphemerisBds.prototype.msg_type = 0x0089;
MsgEphemerisBds.prototype.constructor = MsgEphemerisBds;
MsgEphemerisBds.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContent.prototype.parser })
  .floatle('tgd1')
  .floatle('tgd2')
  .floatle('c_rs')
  .floatle('c_rc')
  .floatle('c_uc')
  .floatle('c_us')
  .floatle('c_ic')
  .floatle('c_is')
  .doublele('dn')
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('inc_dot')
  .doublele('af0')
  .floatle('af1')
  .floatle('af2')
  .nest('toc', { type: GPSTimeSec.prototype.parser })
  .uint8('iode')
  .uint16('iodc');
MsgEphemerisBds.prototype.fieldSpec = [];
MsgEphemerisBds.prototype.fieldSpec.push(['common', EphemerisCommonContent.prototype.fieldSpec]);
MsgEphemerisBds.prototype.fieldSpec.push(['tgd1', 'writeFloatLE', 4]);
MsgEphemerisBds.prototype.fieldSpec.push(['tgd2', 'writeFloatLE', 4]);
MsgEphemerisBds.prototype.fieldSpec.push(['c_rs', 'writeFloatLE', 4]);
MsgEphemerisBds.prototype.fieldSpec.push(['c_rc', 'writeFloatLE', 4]);
MsgEphemerisBds.prototype.fieldSpec.push(['c_uc', 'writeFloatLE', 4]);
MsgEphemerisBds.prototype.fieldSpec.push(['c_us', 'writeFloatLE', 4]);
MsgEphemerisBds.prototype.fieldSpec.push(['c_ic', 'writeFloatLE', 4]);
MsgEphemerisBds.prototype.fieldSpec.push(['c_is', 'writeFloatLE', 4]);
MsgEphemerisBds.prototype.fieldSpec.push(['dn', 'writeDoubleLE', 8]);
MsgEphemerisBds.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgEphemerisBds.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgEphemerisBds.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgEphemerisBds.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgEphemerisBds.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgEphemerisBds.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgEphemerisBds.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgEphemerisBds.prototype.fieldSpec.push(['inc_dot', 'writeDoubleLE', 8]);
MsgEphemerisBds.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgEphemerisBds.prototype.fieldSpec.push(['af1', 'writeFloatLE', 4]);
MsgEphemerisBds.prototype.fieldSpec.push(['af2', 'writeFloatLE', 4]);
MsgEphemerisBds.prototype.fieldSpec.push(['toc', GPSTimeSec.prototype.fieldSpec]);
MsgEphemerisBds.prototype.fieldSpec.push(['iode', 'writeUInt8', 1]);
MsgEphemerisBds.prototype.fieldSpec.push(['iodc', 'writeUInt16LE', 2]);

/**
 * SBP class for message MSG_EPHEMERIS_GAL_DEP_A (0x0095).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContent Values common for all ephemeris types
 * @field bgd_e1e5a number (float, 4 bytes) E1-E5a Broadcast Group Delay
 * @field bgd_e1e5b number (float, 4 bytes) E1-E5b Broadcast Group Delay
 * @field c_rs number (float, 4 bytes) Amplitude of the sine harmonic correction term to the orbit radius
 * @field c_rc number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the orbit radius
 * @field c_uc number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the argument of latitude
 * @field c_us number (float, 4 bytes) Amplitude of the sine harmonic correction term to the argument of latitude
 * @field c_ic number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the angle of inclination
 * @field c_is number (float, 4 bytes) Amplitude of the sine harmonic correction term to the angle of inclination
 * @field dn number (float, 8 bytes) Mean motion difference
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field inc_dot number (float, 8 bytes) Inclination first derivative
 * @field af0 number (float, 8 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 8 bytes) Polynomial clock correction coefficient (clock drift)
 * @field af2 number (float, 4 bytes) Polynomial clock correction coefficient (rate of clock drift)
 * @field toc GPSTimeSec Clock reference
 * @field iode number (unsigned 16-bit int, 2 bytes) Issue of data (IODnav)
 * @field iodc number (unsigned 16-bit int, 2 bytes) Issue of data (IODnav). Always equal to iode
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisGalDepA = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_GAL_DEP_A";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisGalDepA.prototype = Object.create(SBP.prototype);
MsgEphemerisGalDepA.prototype.messageType = "MSG_EPHEMERIS_GAL_DEP_A";
MsgEphemerisGalDepA.prototype.msg_type = 0x0095;
MsgEphemerisGalDepA.prototype.constructor = MsgEphemerisGalDepA;
MsgEphemerisGalDepA.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContent.prototype.parser })
  .floatle('bgd_e1e5a')
  .floatle('bgd_e1e5b')
  .floatle('c_rs')
  .floatle('c_rc')
  .floatle('c_uc')
  .floatle('c_us')
  .floatle('c_ic')
  .floatle('c_is')
  .doublele('dn')
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('inc_dot')
  .doublele('af0')
  .doublele('af1')
  .floatle('af2')
  .nest('toc', { type: GPSTimeSec.prototype.parser })
  .uint16('iode')
  .uint16('iodc');
MsgEphemerisGalDepA.prototype.fieldSpec = [];
MsgEphemerisGalDepA.prototype.fieldSpec.push(['common', EphemerisCommonContent.prototype.fieldSpec]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['bgd_e1e5a', 'writeFloatLE', 4]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['bgd_e1e5b', 'writeFloatLE', 4]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['c_rs', 'writeFloatLE', 4]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['c_rc', 'writeFloatLE', 4]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['c_uc', 'writeFloatLE', 4]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['c_us', 'writeFloatLE', 4]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['c_ic', 'writeFloatLE', 4]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['c_is', 'writeFloatLE', 4]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['dn', 'writeDoubleLE', 8]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['inc_dot', 'writeDoubleLE', 8]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['af1', 'writeDoubleLE', 8]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['af2', 'writeFloatLE', 4]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['toc', GPSTimeSec.prototype.fieldSpec]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['iode', 'writeUInt16LE', 2]);
MsgEphemerisGalDepA.prototype.fieldSpec.push(['iodc', 'writeUInt16LE', 2]);

/**
 * SBP class for message MSG_EPHEMERIS_GAL (0x008D).
 *
 * The ephemeris message returns a set of satellite orbit parameters that is used
 * to calculate Galileo satellite position, velocity, and clock offset. Please see
 * the Signal In Space ICD OS SIS ICD, Issue 1.3, December 2016 for more details.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContent Values common for all ephemeris types
 * @field bgd_e1e5a number (float, 4 bytes) E1-E5a Broadcast Group Delay
 * @field bgd_e1e5b number (float, 4 bytes) E1-E5b Broadcast Group Delay
 * @field c_rs number (float, 4 bytes) Amplitude of the sine harmonic correction term to the orbit radius
 * @field c_rc number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the orbit radius
 * @field c_uc number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the argument of latitude
 * @field c_us number (float, 4 bytes) Amplitude of the sine harmonic correction term to the argument of latitude
 * @field c_ic number (float, 4 bytes) Amplitude of the cosine harmonic correction term to the angle of inclination
 * @field c_is number (float, 4 bytes) Amplitude of the sine harmonic correction term to the angle of inclination
 * @field dn number (float, 8 bytes) Mean motion difference
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field inc_dot number (float, 8 bytes) Inclination first derivative
 * @field af0 number (float, 8 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 8 bytes) Polynomial clock correction coefficient (clock drift)
 * @field af2 number (float, 4 bytes) Polynomial clock correction coefficient (rate of clock drift)
 * @field toc GPSTimeSec Clock reference
 * @field iode number (unsigned 16-bit int, 2 bytes) Issue of data (IODnav)
 * @field iodc number (unsigned 16-bit int, 2 bytes) Issue of data (IODnav). Always equal to iode
 * @field source number (unsigned 8-bit int, 1 byte) 0=I/NAV, 1=F/NAV
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisGal = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_GAL";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisGal.prototype = Object.create(SBP.prototype);
MsgEphemerisGal.prototype.messageType = "MSG_EPHEMERIS_GAL";
MsgEphemerisGal.prototype.msg_type = 0x008D;
MsgEphemerisGal.prototype.constructor = MsgEphemerisGal;
MsgEphemerisGal.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContent.prototype.parser })
  .floatle('bgd_e1e5a')
  .floatle('bgd_e1e5b')
  .floatle('c_rs')
  .floatle('c_rc')
  .floatle('c_uc')
  .floatle('c_us')
  .floatle('c_ic')
  .floatle('c_is')
  .doublele('dn')
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('inc_dot')
  .doublele('af0')
  .doublele('af1')
  .floatle('af2')
  .nest('toc', { type: GPSTimeSec.prototype.parser })
  .uint16('iode')
  .uint16('iodc')
  .uint8('source');
MsgEphemerisGal.prototype.fieldSpec = [];
MsgEphemerisGal.prototype.fieldSpec.push(['common', EphemerisCommonContent.prototype.fieldSpec]);
MsgEphemerisGal.prototype.fieldSpec.push(['bgd_e1e5a', 'writeFloatLE', 4]);
MsgEphemerisGal.prototype.fieldSpec.push(['bgd_e1e5b', 'writeFloatLE', 4]);
MsgEphemerisGal.prototype.fieldSpec.push(['c_rs', 'writeFloatLE', 4]);
MsgEphemerisGal.prototype.fieldSpec.push(['c_rc', 'writeFloatLE', 4]);
MsgEphemerisGal.prototype.fieldSpec.push(['c_uc', 'writeFloatLE', 4]);
MsgEphemerisGal.prototype.fieldSpec.push(['c_us', 'writeFloatLE', 4]);
MsgEphemerisGal.prototype.fieldSpec.push(['c_ic', 'writeFloatLE', 4]);
MsgEphemerisGal.prototype.fieldSpec.push(['c_is', 'writeFloatLE', 4]);
MsgEphemerisGal.prototype.fieldSpec.push(['dn', 'writeDoubleLE', 8]);
MsgEphemerisGal.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgEphemerisGal.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgEphemerisGal.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgEphemerisGal.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgEphemerisGal.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgEphemerisGal.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgEphemerisGal.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgEphemerisGal.prototype.fieldSpec.push(['inc_dot', 'writeDoubleLE', 8]);
MsgEphemerisGal.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgEphemerisGal.prototype.fieldSpec.push(['af1', 'writeDoubleLE', 8]);
MsgEphemerisGal.prototype.fieldSpec.push(['af2', 'writeFloatLE', 4]);
MsgEphemerisGal.prototype.fieldSpec.push(['toc', GPSTimeSec.prototype.fieldSpec]);
MsgEphemerisGal.prototype.fieldSpec.push(['iode', 'writeUInt16LE', 2]);
MsgEphemerisGal.prototype.fieldSpec.push(['iodc', 'writeUInt16LE', 2]);
MsgEphemerisGal.prototype.fieldSpec.push(['source', 'writeUInt8', 1]);

/**
 * SBP class for message MSG_EPHEMERIS_SBAS_DEP_A (0x0082).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContentDepA Values common for all ephemeris types
 * @field pos array Position of the GEO at time toe
 * @field vel array Velocity of the GEO at time toe
 * @field acc array Acceleration of the GEO at time toe
 * @field a_gf0 number (float, 8 bytes) Time offset of the GEO clock w.r.t. SBAS Network Time
 * @field a_gf1 number (float, 8 bytes) Drift of the GEO clock w.r.t. SBAS Network Time
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisSbasDepA = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_SBAS_DEP_A";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisSbasDepA.prototype = Object.create(SBP.prototype);
MsgEphemerisSbasDepA.prototype.messageType = "MSG_EPHEMERIS_SBAS_DEP_A";
MsgEphemerisSbasDepA.prototype.msg_type = 0x0082;
MsgEphemerisSbasDepA.prototype.constructor = MsgEphemerisSbasDepA;
MsgEphemerisSbasDepA.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContentDepA.prototype.parser })
  .array('pos', { length: 3, type: 'doublele' })
  .array('vel', { length: 3, type: 'doublele' })
  .array('acc', { length: 3, type: 'doublele' })
  .doublele('a_gf0')
  .doublele('a_gf1');
MsgEphemerisSbasDepA.prototype.fieldSpec = [];
MsgEphemerisSbasDepA.prototype.fieldSpec.push(['common', EphemerisCommonContentDepA.prototype.fieldSpec]);
MsgEphemerisSbasDepA.prototype.fieldSpec.push(['pos', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisSbasDepA.prototype.fieldSpec.push(['vel', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisSbasDepA.prototype.fieldSpec.push(['acc', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisSbasDepA.prototype.fieldSpec.push(['a_gf0', 'writeDoubleLE', 8]);
MsgEphemerisSbasDepA.prototype.fieldSpec.push(['a_gf1', 'writeDoubleLE', 8]);

/**
 * SBP class for message MSG_EPHEMERIS_GLO_DEP_A (0x0083).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContentDepA Values common for all ephemeris types
 * @field gamma number (float, 8 bytes) Relative deviation of predicted carrier frequency from nominal
 * @field tau number (float, 8 bytes) Correction to the SV time
 * @field pos array Position of the SV at tb in PZ-90.02 coordinates system
 * @field vel array Velocity vector of the SV at tb in PZ-90.02 coordinates system
 * @field acc array Acceleration vector of the SV at tb in PZ-90.02 coordinates sys
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisGloDepA = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_GLO_DEP_A";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisGloDepA.prototype = Object.create(SBP.prototype);
MsgEphemerisGloDepA.prototype.messageType = "MSG_EPHEMERIS_GLO_DEP_A";
MsgEphemerisGloDepA.prototype.msg_type = 0x0083;
MsgEphemerisGloDepA.prototype.constructor = MsgEphemerisGloDepA;
MsgEphemerisGloDepA.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContentDepA.prototype.parser })
  .doublele('gamma')
  .doublele('tau')
  .array('pos', { length: 3, type: 'doublele' })
  .array('vel', { length: 3, type: 'doublele' })
  .array('acc', { length: 3, type: 'doublele' });
MsgEphemerisGloDepA.prototype.fieldSpec = [];
MsgEphemerisGloDepA.prototype.fieldSpec.push(['common', EphemerisCommonContentDepA.prototype.fieldSpec]);
MsgEphemerisGloDepA.prototype.fieldSpec.push(['gamma', 'writeDoubleLE', 8]);
MsgEphemerisGloDepA.prototype.fieldSpec.push(['tau', 'writeDoubleLE', 8]);
MsgEphemerisGloDepA.prototype.fieldSpec.push(['pos', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGloDepA.prototype.fieldSpec.push(['vel', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGloDepA.prototype.fieldSpec.push(['acc', 'array', 'writeDoubleLE', function () { return 8; }, 3]);

/**
 * SBP class for message MSG_EPHEMERIS_SBAS_DEP_B (0x0084).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContentDepB Values common for all ephemeris types
 * @field pos array Position of the GEO at time toe
 * @field vel array Velocity of the GEO at time toe
 * @field acc array Acceleration of the GEO at time toe
 * @field a_gf0 number (float, 8 bytes) Time offset of the GEO clock w.r.t. SBAS Network Time
 * @field a_gf1 number (float, 8 bytes) Drift of the GEO clock w.r.t. SBAS Network Time
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisSbasDepB = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_SBAS_DEP_B";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisSbasDepB.prototype = Object.create(SBP.prototype);
MsgEphemerisSbasDepB.prototype.messageType = "MSG_EPHEMERIS_SBAS_DEP_B";
MsgEphemerisSbasDepB.prototype.msg_type = 0x0084;
MsgEphemerisSbasDepB.prototype.constructor = MsgEphemerisSbasDepB;
MsgEphemerisSbasDepB.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContentDepB.prototype.parser })
  .array('pos', { length: 3, type: 'doublele' })
  .array('vel', { length: 3, type: 'doublele' })
  .array('acc', { length: 3, type: 'doublele' })
  .doublele('a_gf0')
  .doublele('a_gf1');
MsgEphemerisSbasDepB.prototype.fieldSpec = [];
MsgEphemerisSbasDepB.prototype.fieldSpec.push(['common', EphemerisCommonContentDepB.prototype.fieldSpec]);
MsgEphemerisSbasDepB.prototype.fieldSpec.push(['pos', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisSbasDepB.prototype.fieldSpec.push(['vel', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisSbasDepB.prototype.fieldSpec.push(['acc', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisSbasDepB.prototype.fieldSpec.push(['a_gf0', 'writeDoubleLE', 8]);
MsgEphemerisSbasDepB.prototype.fieldSpec.push(['a_gf1', 'writeDoubleLE', 8]);

/**
 * SBP class for message MSG_EPHEMERIS_SBAS (0x008C).
 *
 
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContent Values common for all ephemeris types
 * @field pos array Position of the GEO at time toe
 * @field vel array Velocity of the GEO at time toe
 * @field acc array Acceleration of the GEO at time toe
 * @field a_gf0 number (float, 4 bytes) Time offset of the GEO clock w.r.t. SBAS Network Time
 * @field a_gf1 number (float, 4 bytes) Drift of the GEO clock w.r.t. SBAS Network Time
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisSbas = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_SBAS";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisSbas.prototype = Object.create(SBP.prototype);
MsgEphemerisSbas.prototype.messageType = "MSG_EPHEMERIS_SBAS";
MsgEphemerisSbas.prototype.msg_type = 0x008C;
MsgEphemerisSbas.prototype.constructor = MsgEphemerisSbas;
MsgEphemerisSbas.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContent.prototype.parser })
  .array('pos', { length: 3, type: 'doublele' })
  .array('vel', { length: 3, type: 'floatle' })
  .array('acc', { length: 3, type: 'floatle' })
  .floatle('a_gf0')
  .floatle('a_gf1');
MsgEphemerisSbas.prototype.fieldSpec = [];
MsgEphemerisSbas.prototype.fieldSpec.push(['common', EphemerisCommonContent.prototype.fieldSpec]);
MsgEphemerisSbas.prototype.fieldSpec.push(['pos', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisSbas.prototype.fieldSpec.push(['vel', 'array', 'writeFloatLE', function () { return 4; }, 3]);
MsgEphemerisSbas.prototype.fieldSpec.push(['acc', 'array', 'writeFloatLE', function () { return 4; }, 3]);
MsgEphemerisSbas.prototype.fieldSpec.push(['a_gf0', 'writeFloatLE', 4]);
MsgEphemerisSbas.prototype.fieldSpec.push(['a_gf1', 'writeFloatLE', 4]);

/**
 * SBP class for message MSG_EPHEMERIS_GLO_DEP_B (0x0085).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContentDepB Values common for all ephemeris types
 * @field gamma number (float, 8 bytes) Relative deviation of predicted carrier frequency from nominal
 * @field tau number (float, 8 bytes) Correction to the SV time
 * @field pos array Position of the SV at tb in PZ-90.02 coordinates system
 * @field vel array Velocity vector of the SV at tb in PZ-90.02 coordinates system
 * @field acc array Acceleration vector of the SV at tb in PZ-90.02 coordinates sys
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisGloDepB = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_GLO_DEP_B";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisGloDepB.prototype = Object.create(SBP.prototype);
MsgEphemerisGloDepB.prototype.messageType = "MSG_EPHEMERIS_GLO_DEP_B";
MsgEphemerisGloDepB.prototype.msg_type = 0x0085;
MsgEphemerisGloDepB.prototype.constructor = MsgEphemerisGloDepB;
MsgEphemerisGloDepB.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContentDepB.prototype.parser })
  .doublele('gamma')
  .doublele('tau')
  .array('pos', { length: 3, type: 'doublele' })
  .array('vel', { length: 3, type: 'doublele' })
  .array('acc', { length: 3, type: 'doublele' });
MsgEphemerisGloDepB.prototype.fieldSpec = [];
MsgEphemerisGloDepB.prototype.fieldSpec.push(['common', EphemerisCommonContentDepB.prototype.fieldSpec]);
MsgEphemerisGloDepB.prototype.fieldSpec.push(['gamma', 'writeDoubleLE', 8]);
MsgEphemerisGloDepB.prototype.fieldSpec.push(['tau', 'writeDoubleLE', 8]);
MsgEphemerisGloDepB.prototype.fieldSpec.push(['pos', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGloDepB.prototype.fieldSpec.push(['vel', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGloDepB.prototype.fieldSpec.push(['acc', 'array', 'writeDoubleLE', function () { return 8; }, 3]);

/**
 * SBP class for message MSG_EPHEMERIS_GLO_DEP_C (0x0087).
 *
 * The ephemeris message returns a set of satellite orbit parameters that is used
 * to calculate GLO satellite position, velocity, and clock offset. Please see the
 * GLO ICD 5.1 "Table 4.5 Characteristics of words of immediate information
 * (ephemeris parameters)" for more details.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContentDepB Values common for all ephemeris types
 * @field gamma number (float, 8 bytes) Relative deviation of predicted carrier frequency from nominal
 * @field tau number (float, 8 bytes) Correction to the SV time
 * @field d_tau number (float, 8 bytes) Equipment delay between L1 and L2
 * @field pos array Position of the SV at tb in PZ-90.02 coordinates system
 * @field vel array Velocity vector of the SV at tb in PZ-90.02 coordinates system
 * @field acc array Acceleration vector of the SV at tb in PZ-90.02 coordinates sys
 * @field fcn number (unsigned 8-bit int, 1 byte) Frequency slot. FCN+8 (that is [1..14]). 0 or 0xFF for invalid
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisGloDepC = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_GLO_DEP_C";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisGloDepC.prototype = Object.create(SBP.prototype);
MsgEphemerisGloDepC.prototype.messageType = "MSG_EPHEMERIS_GLO_DEP_C";
MsgEphemerisGloDepC.prototype.msg_type = 0x0087;
MsgEphemerisGloDepC.prototype.constructor = MsgEphemerisGloDepC;
MsgEphemerisGloDepC.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContentDepB.prototype.parser })
  .doublele('gamma')
  .doublele('tau')
  .doublele('d_tau')
  .array('pos', { length: 3, type: 'doublele' })
  .array('vel', { length: 3, type: 'doublele' })
  .array('acc', { length: 3, type: 'doublele' })
  .uint8('fcn');
MsgEphemerisGloDepC.prototype.fieldSpec = [];
MsgEphemerisGloDepC.prototype.fieldSpec.push(['common', EphemerisCommonContentDepB.prototype.fieldSpec]);
MsgEphemerisGloDepC.prototype.fieldSpec.push(['gamma', 'writeDoubleLE', 8]);
MsgEphemerisGloDepC.prototype.fieldSpec.push(['tau', 'writeDoubleLE', 8]);
MsgEphemerisGloDepC.prototype.fieldSpec.push(['d_tau', 'writeDoubleLE', 8]);
MsgEphemerisGloDepC.prototype.fieldSpec.push(['pos', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGloDepC.prototype.fieldSpec.push(['vel', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGloDepC.prototype.fieldSpec.push(['acc', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGloDepC.prototype.fieldSpec.push(['fcn', 'writeUInt8', 1]);

/**
 * SBP class for message MSG_EPHEMERIS_GLO_DEP_D (0x0088).
 *
 * This observation message has been deprecated in favor of ephemeris message using
 * floats for size reduction.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContentDepB Values common for all ephemeris types
 * @field gamma number (float, 8 bytes) Relative deviation of predicted carrier frequency from nominal
 * @field tau number (float, 8 bytes) Correction to the SV time
 * @field d_tau number (float, 8 bytes) Equipment delay between L1 and L2
 * @field pos array Position of the SV at tb in PZ-90.02 coordinates system
 * @field vel array Velocity vector of the SV at tb in PZ-90.02 coordinates system
 * @field acc array Acceleration vector of the SV at tb in PZ-90.02 coordinates sys
 * @field fcn number (unsigned 8-bit int, 1 byte) Frequency slot. FCN+8 (that is [1..14]). 0 or 0xFF for invalid
 * @field iod number (unsigned 8-bit int, 1 byte) Issue of data. Equal to the 7 bits of the immediate data word t_b
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisGloDepD = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_GLO_DEP_D";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisGloDepD.prototype = Object.create(SBP.prototype);
MsgEphemerisGloDepD.prototype.messageType = "MSG_EPHEMERIS_GLO_DEP_D";
MsgEphemerisGloDepD.prototype.msg_type = 0x0088;
MsgEphemerisGloDepD.prototype.constructor = MsgEphemerisGloDepD;
MsgEphemerisGloDepD.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContentDepB.prototype.parser })
  .doublele('gamma')
  .doublele('tau')
  .doublele('d_tau')
  .array('pos', { length: 3, type: 'doublele' })
  .array('vel', { length: 3, type: 'doublele' })
  .array('acc', { length: 3, type: 'doublele' })
  .uint8('fcn')
  .uint8('iod');
MsgEphemerisGloDepD.prototype.fieldSpec = [];
MsgEphemerisGloDepD.prototype.fieldSpec.push(['common', EphemerisCommonContentDepB.prototype.fieldSpec]);
MsgEphemerisGloDepD.prototype.fieldSpec.push(['gamma', 'writeDoubleLE', 8]);
MsgEphemerisGloDepD.prototype.fieldSpec.push(['tau', 'writeDoubleLE', 8]);
MsgEphemerisGloDepD.prototype.fieldSpec.push(['d_tau', 'writeDoubleLE', 8]);
MsgEphemerisGloDepD.prototype.fieldSpec.push(['pos', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGloDepD.prototype.fieldSpec.push(['vel', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGloDepD.prototype.fieldSpec.push(['acc', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGloDepD.prototype.fieldSpec.push(['fcn', 'writeUInt8', 1]);
MsgEphemerisGloDepD.prototype.fieldSpec.push(['iod', 'writeUInt8', 1]);

/**
 * SBP class for message MSG_EPHEMERIS_GLO (0x008B).
 *
 * The ephemeris message returns a set of satellite orbit parameters that is used
 * to calculate GLO satellite position, velocity, and clock offset. Please see the
 * GLO ICD 5.1 "Table 4.5 Characteristics of words of immediate information
 * (ephemeris parameters)" for more details.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common EphemerisCommonContent Values common for all ephemeris types
 * @field gamma number (float, 4 bytes) Relative deviation of predicted carrier frequency from nominal
 * @field tau number (float, 4 bytes) Correction to the SV time
 * @field d_tau number (float, 4 bytes) Equipment delay between L1 and L2
 * @field pos array Position of the SV at tb in PZ-90.02 coordinates system
 * @field vel array Velocity vector of the SV at tb in PZ-90.02 coordinates system
 * @field acc array Acceleration vector of the SV at tb in PZ-90.02 coordinates sys
 * @field fcn number (unsigned 8-bit int, 1 byte) Frequency slot. FCN+8 (that is [1..14]). 0 or 0xFF for invalid
 * @field iod number (unsigned 8-bit int, 1 byte) Issue of data. Equal to the 7 bits of the immediate data word t_b
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisGlo = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_GLO";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisGlo.prototype = Object.create(SBP.prototype);
MsgEphemerisGlo.prototype.messageType = "MSG_EPHEMERIS_GLO";
MsgEphemerisGlo.prototype.msg_type = 0x008B;
MsgEphemerisGlo.prototype.constructor = MsgEphemerisGlo;
MsgEphemerisGlo.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: EphemerisCommonContent.prototype.parser })
  .floatle('gamma')
  .floatle('tau')
  .floatle('d_tau')
  .array('pos', { length: 3, type: 'doublele' })
  .array('vel', { length: 3, type: 'doublele' })
  .array('acc', { length: 3, type: 'floatle' })
  .uint8('fcn')
  .uint8('iod');
MsgEphemerisGlo.prototype.fieldSpec = [];
MsgEphemerisGlo.prototype.fieldSpec.push(['common', EphemerisCommonContent.prototype.fieldSpec]);
MsgEphemerisGlo.prototype.fieldSpec.push(['gamma', 'writeFloatLE', 4]);
MsgEphemerisGlo.prototype.fieldSpec.push(['tau', 'writeFloatLE', 4]);
MsgEphemerisGlo.prototype.fieldSpec.push(['d_tau', 'writeFloatLE', 4]);
MsgEphemerisGlo.prototype.fieldSpec.push(['pos', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGlo.prototype.fieldSpec.push(['vel', 'array', 'writeDoubleLE', function () { return 8; }, 3]);
MsgEphemerisGlo.prototype.fieldSpec.push(['acc', 'array', 'writeFloatLE', function () { return 4; }, 3]);
MsgEphemerisGlo.prototype.fieldSpec.push(['fcn', 'writeUInt8', 1]);
MsgEphemerisGlo.prototype.fieldSpec.push(['iod', 'writeUInt8', 1]);

/**
 * SBP class for message MSG_EPHEMERIS_DEP_D (0x0080).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field tgd number (float, 8 bytes) Group delay differential between L1 and L2
 * @field c_rs number (float, 8 bytes) Amplitude of the sine harmonic correction term to the orbit radius
 * @field c_rc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the orbit radius
 * @field c_uc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the argument of latitude
 * @field c_us number (float, 8 bytes) Amplitude of the sine harmonic correction term to the argument of latitude
 * @field c_ic number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the angle of inclination
 * @field c_is number (float, 8 bytes) Amplitude of the sine harmonic correction term to the angle of inclination
 * @field dn number (float, 8 bytes) Mean motion difference
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field inc_dot number (float, 8 bytes) Inclination first derivative
 * @field af0 number (float, 8 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 8 bytes) Polynomial clock correction coefficient (clock drift)
 * @field af2 number (float, 8 bytes) Polynomial clock correction coefficient (rate of clock drift)
 * @field toe_tow number (float, 8 bytes) Time of week
 * @field toe_wn number (unsigned 16-bit int, 2 bytes) Week number
 * @field toc_tow number (float, 8 bytes) Clock reference time of week
 * @field toc_wn number (unsigned 16-bit int, 2 bytes) Clock reference week number
 * @field valid number (unsigned 8-bit int, 1 byte) Is valid?
 * @field healthy number (unsigned 8-bit int, 1 byte) Satellite is healthy?
 * @field sid GnssSignalDep GNSS signal identifier
 * @field iode number (unsigned 8-bit int, 1 byte) Issue of ephemeris data
 * @field iodc number (unsigned 16-bit int, 2 bytes) Issue of clock data
 * @field reserved number (unsigned 32-bit int, 4 bytes) Reserved field
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisDepD = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_DEP_D";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisDepD.prototype = Object.create(SBP.prototype);
MsgEphemerisDepD.prototype.messageType = "MSG_EPHEMERIS_DEP_D";
MsgEphemerisDepD.prototype.msg_type = 0x0080;
MsgEphemerisDepD.prototype.constructor = MsgEphemerisDepD;
MsgEphemerisDepD.prototype.parser = new Parser()
  .endianess('little')
  .doublele('tgd')
  .doublele('c_rs')
  .doublele('c_rc')
  .doublele('c_uc')
  .doublele('c_us')
  .doublele('c_ic')
  .doublele('c_is')
  .doublele('dn')
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('inc_dot')
  .doublele('af0')
  .doublele('af1')
  .doublele('af2')
  .doublele('toe_tow')
  .uint16('toe_wn')
  .doublele('toc_tow')
  .uint16('toc_wn')
  .uint8('valid')
  .uint8('healthy')
  .nest('sid', { type: GnssSignalDep.prototype.parser })
  .uint8('iode')
  .uint16('iodc')
  .uint32('reserved');
MsgEphemerisDepD.prototype.fieldSpec = [];
MsgEphemerisDepD.prototype.fieldSpec.push(['tgd', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['c_rs', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['c_rc', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['c_uc', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['c_us', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['c_ic', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['c_is', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['dn', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['inc_dot', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['af1', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['af2', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['toe_tow', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['toe_wn', 'writeUInt16LE', 2]);
MsgEphemerisDepD.prototype.fieldSpec.push(['toc_tow', 'writeDoubleLE', 8]);
MsgEphemerisDepD.prototype.fieldSpec.push(['toc_wn', 'writeUInt16LE', 2]);
MsgEphemerisDepD.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
MsgEphemerisDepD.prototype.fieldSpec.push(['healthy', 'writeUInt8', 1]);
MsgEphemerisDepD.prototype.fieldSpec.push(['sid', GnssSignalDep.prototype.fieldSpec]);
MsgEphemerisDepD.prototype.fieldSpec.push(['iode', 'writeUInt8', 1]);
MsgEphemerisDepD.prototype.fieldSpec.push(['iodc', 'writeUInt16LE', 2]);
MsgEphemerisDepD.prototype.fieldSpec.push(['reserved', 'writeUInt32LE', 4]);

/**
 * SBP class for message MSG_EPHEMERIS_DEP_A (0x001A).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field tgd number (float, 8 bytes) Group delay differential between L1 and L2
 * @field c_rs number (float, 8 bytes) Amplitude of the sine harmonic correction term to the orbit radius
 * @field c_rc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the orbit radius
 * @field c_uc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the argument of latitude
 * @field c_us number (float, 8 bytes) Amplitude of the sine harmonic correction term to the argument of latitude
 * @field c_ic number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the angle of inclination
 * @field c_is number (float, 8 bytes) Amplitude of the sine harmonic correction term to the angle of inclination
 * @field dn number (float, 8 bytes) Mean motion difference
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field inc_dot number (float, 8 bytes) Inclination first derivative
 * @field af0 number (float, 8 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 8 bytes) Polynomial clock correction coefficient (clock drift)
 * @field af2 number (float, 8 bytes) Polynomial clock correction coefficient (rate of clock drift)
 * @field toe_tow number (float, 8 bytes) Time of week
 * @field toe_wn number (unsigned 16-bit int, 2 bytes) Week number
 * @field toc_tow number (float, 8 bytes) Clock reference time of week
 * @field toc_wn number (unsigned 16-bit int, 2 bytes) Clock reference week number
 * @field valid number (unsigned 8-bit int, 1 byte) Is valid?
 * @field healthy number (unsigned 8-bit int, 1 byte) Satellite is healthy?
 * @field prn number (unsigned 8-bit int, 1 byte) PRN being tracked
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisDepA = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_DEP_A";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisDepA.prototype = Object.create(SBP.prototype);
MsgEphemerisDepA.prototype.messageType = "MSG_EPHEMERIS_DEP_A";
MsgEphemerisDepA.prototype.msg_type = 0x001A;
MsgEphemerisDepA.prototype.constructor = MsgEphemerisDepA;
MsgEphemerisDepA.prototype.parser = new Parser()
  .endianess('little')
  .doublele('tgd')
  .doublele('c_rs')
  .doublele('c_rc')
  .doublele('c_uc')
  .doublele('c_us')
  .doublele('c_ic')
  .doublele('c_is')
  .doublele('dn')
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('inc_dot')
  .doublele('af0')
  .doublele('af1')
  .doublele('af2')
  .doublele('toe_tow')
  .uint16('toe_wn')
  .doublele('toc_tow')
  .uint16('toc_wn')
  .uint8('valid')
  .uint8('healthy')
  .uint8('prn');
MsgEphemerisDepA.prototype.fieldSpec = [];
MsgEphemerisDepA.prototype.fieldSpec.push(['tgd', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['c_rs', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['c_rc', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['c_uc', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['c_us', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['c_ic', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['c_is', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['dn', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['inc_dot', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['af1', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['af2', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['toe_tow', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['toe_wn', 'writeUInt16LE', 2]);
MsgEphemerisDepA.prototype.fieldSpec.push(['toc_tow', 'writeDoubleLE', 8]);
MsgEphemerisDepA.prototype.fieldSpec.push(['toc_wn', 'writeUInt16LE', 2]);
MsgEphemerisDepA.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
MsgEphemerisDepA.prototype.fieldSpec.push(['healthy', 'writeUInt8', 1]);
MsgEphemerisDepA.prototype.fieldSpec.push(['prn', 'writeUInt8', 1]);

/**
 * SBP class for message MSG_EPHEMERIS_DEP_B (0x0046).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field tgd number (float, 8 bytes) Group delay differential between L1 and L2
 * @field c_rs number (float, 8 bytes) Amplitude of the sine harmonic correction term to the orbit radius
 * @field c_rc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the orbit radius
 * @field c_uc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the argument of latitude
 * @field c_us number (float, 8 bytes) Amplitude of the sine harmonic correction term to the argument of latitude
 * @field c_ic number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the angle of inclination
 * @field c_is number (float, 8 bytes) Amplitude of the sine harmonic correction term to the angle of inclination
 * @field dn number (float, 8 bytes) Mean motion difference
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field inc_dot number (float, 8 bytes) Inclination first derivative
 * @field af0 number (float, 8 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 8 bytes) Polynomial clock correction coefficient (clock drift)
 * @field af2 number (float, 8 bytes) Polynomial clock correction coefficient (rate of clock drift)
 * @field toe_tow number (float, 8 bytes) Time of week
 * @field toe_wn number (unsigned 16-bit int, 2 bytes) Week number
 * @field toc_tow number (float, 8 bytes) Clock reference time of week
 * @field toc_wn number (unsigned 16-bit int, 2 bytes) Clock reference week number
 * @field valid number (unsigned 8-bit int, 1 byte) Is valid?
 * @field healthy number (unsigned 8-bit int, 1 byte) Satellite is healthy?
 * @field prn number (unsigned 8-bit int, 1 byte) PRN being tracked
 * @field iode number (unsigned 8-bit int, 1 byte) Issue of ephemeris data
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisDepB = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_DEP_B";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisDepB.prototype = Object.create(SBP.prototype);
MsgEphemerisDepB.prototype.messageType = "MSG_EPHEMERIS_DEP_B";
MsgEphemerisDepB.prototype.msg_type = 0x0046;
MsgEphemerisDepB.prototype.constructor = MsgEphemerisDepB;
MsgEphemerisDepB.prototype.parser = new Parser()
  .endianess('little')
  .doublele('tgd')
  .doublele('c_rs')
  .doublele('c_rc')
  .doublele('c_uc')
  .doublele('c_us')
  .doublele('c_ic')
  .doublele('c_is')
  .doublele('dn')
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('inc_dot')
  .doublele('af0')
  .doublele('af1')
  .doublele('af2')
  .doublele('toe_tow')
  .uint16('toe_wn')
  .doublele('toc_tow')
  .uint16('toc_wn')
  .uint8('valid')
  .uint8('healthy')
  .uint8('prn')
  .uint8('iode');
MsgEphemerisDepB.prototype.fieldSpec = [];
MsgEphemerisDepB.prototype.fieldSpec.push(['tgd', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['c_rs', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['c_rc', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['c_uc', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['c_us', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['c_ic', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['c_is', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['dn', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['inc_dot', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['af1', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['af2', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['toe_tow', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['toe_wn', 'writeUInt16LE', 2]);
MsgEphemerisDepB.prototype.fieldSpec.push(['toc_tow', 'writeDoubleLE', 8]);
MsgEphemerisDepB.prototype.fieldSpec.push(['toc_wn', 'writeUInt16LE', 2]);
MsgEphemerisDepB.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
MsgEphemerisDepB.prototype.fieldSpec.push(['healthy', 'writeUInt8', 1]);
MsgEphemerisDepB.prototype.fieldSpec.push(['prn', 'writeUInt8', 1]);
MsgEphemerisDepB.prototype.fieldSpec.push(['iode', 'writeUInt8', 1]);

/**
 * SBP class for message MSG_EPHEMERIS_DEP_C (0x0047).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field tgd number (float, 8 bytes) Group delay differential between L1 and L2
 * @field c_rs number (float, 8 bytes) Amplitude of the sine harmonic correction term to the orbit radius
 * @field c_rc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the orbit radius
 * @field c_uc number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the argument of latitude
 * @field c_us number (float, 8 bytes) Amplitude of the sine harmonic correction term to the argument of latitude
 * @field c_ic number (float, 8 bytes) Amplitude of the cosine harmonic correction term to the angle of inclination
 * @field c_is number (float, 8 bytes) Amplitude of the sine harmonic correction term to the angle of inclination
 * @field dn number (float, 8 bytes) Mean motion difference
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field inc_dot number (float, 8 bytes) Inclination first derivative
 * @field af0 number (float, 8 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 8 bytes) Polynomial clock correction coefficient (clock drift)
 * @field af2 number (float, 8 bytes) Polynomial clock correction coefficient (rate of clock drift)
 * @field toe_tow number (float, 8 bytes) Time of week
 * @field toe_wn number (unsigned 16-bit int, 2 bytes) Week number
 * @field toc_tow number (float, 8 bytes) Clock reference time of week
 * @field toc_wn number (unsigned 16-bit int, 2 bytes) Clock reference week number
 * @field valid number (unsigned 8-bit int, 1 byte) Is valid?
 * @field healthy number (unsigned 8-bit int, 1 byte) Satellite is healthy?
 * @field sid GnssSignalDep GNSS signal identifier
 * @field iode number (unsigned 8-bit int, 1 byte) Issue of ephemeris data
 * @field iodc number (unsigned 16-bit int, 2 bytes) Issue of clock data
 * @field reserved number (unsigned 32-bit int, 4 bytes) Reserved field
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgEphemerisDepC = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_EPHEMERIS_DEP_C";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgEphemerisDepC.prototype = Object.create(SBP.prototype);
MsgEphemerisDepC.prototype.messageType = "MSG_EPHEMERIS_DEP_C";
MsgEphemerisDepC.prototype.msg_type = 0x0047;
MsgEphemerisDepC.prototype.constructor = MsgEphemerisDepC;
MsgEphemerisDepC.prototype.parser = new Parser()
  .endianess('little')
  .doublele('tgd')
  .doublele('c_rs')
  .doublele('c_rc')
  .doublele('c_uc')
  .doublele('c_us')
  .doublele('c_ic')
  .doublele('c_is')
  .doublele('dn')
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('inc_dot')
  .doublele('af0')
  .doublele('af1')
  .doublele('af2')
  .doublele('toe_tow')
  .uint16('toe_wn')
  .doublele('toc_tow')
  .uint16('toc_wn')
  .uint8('valid')
  .uint8('healthy')
  .nest('sid', { type: GnssSignalDep.prototype.parser })
  .uint8('iode')
  .uint16('iodc')
  .uint32('reserved');
MsgEphemerisDepC.prototype.fieldSpec = [];
MsgEphemerisDepC.prototype.fieldSpec.push(['tgd', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['c_rs', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['c_rc', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['c_uc', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['c_us', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['c_ic', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['c_is', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['dn', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['inc_dot', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['af1', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['af2', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['toe_tow', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['toe_wn', 'writeUInt16LE', 2]);
MsgEphemerisDepC.prototype.fieldSpec.push(['toc_tow', 'writeDoubleLE', 8]);
MsgEphemerisDepC.prototype.fieldSpec.push(['toc_wn', 'writeUInt16LE', 2]);
MsgEphemerisDepC.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
MsgEphemerisDepC.prototype.fieldSpec.push(['healthy', 'writeUInt8', 1]);
MsgEphemerisDepC.prototype.fieldSpec.push(['sid', GnssSignalDep.prototype.fieldSpec]);
MsgEphemerisDepC.prototype.fieldSpec.push(['iode', 'writeUInt8', 1]);
MsgEphemerisDepC.prototype.fieldSpec.push(['iodc', 'writeUInt16LE', 2]);
MsgEphemerisDepC.prototype.fieldSpec.push(['reserved', 'writeUInt32LE', 4]);

/**
 * SBP class for message fragment ObservationHeaderDep
 *
 * Header of a GPS observation message.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field t GPSTimeDep GPS time of this observation
 * @field n_obs number (unsigned 8-bit int, 1 byte) Total number of observations. First nibble is the size of the sequence (n),
 *   second nibble is the zero-indexed counter (ith packet of n)
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let ObservationHeaderDep = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "ObservationHeaderDep";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
ObservationHeaderDep.prototype = Object.create(SBP.prototype);
ObservationHeaderDep.prototype.messageType = "ObservationHeaderDep";
ObservationHeaderDep.prototype.constructor = ObservationHeaderDep;
ObservationHeaderDep.prototype.parser = new Parser()
  .endianess('little')
  .nest('t', { type: GPSTimeDep.prototype.parser })
  .uint8('n_obs');
ObservationHeaderDep.prototype.fieldSpec = [];
ObservationHeaderDep.prototype.fieldSpec.push(['t', GPSTimeDep.prototype.fieldSpec]);
ObservationHeaderDep.prototype.fieldSpec.push(['n_obs', 'writeUInt8', 1]);

/**
 * SBP class for message fragment CarrierPhaseDepA
 *
 * Carrier phase measurement in cycles represented as a 40-bit fixed point number
 * with Q32.8 layout, i.e. 32-bits of whole cycles and 8-bits of fractional cycles.
 * This has the opposite sign convention than a typical GPS receiver and the phase
 * has the opposite sign as the pseudorange.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field i number (signed 32-bit int, 4 bytes) Carrier phase whole cycles
 * @field f number (unsigned 8-bit int, 1 byte) Carrier phase fractional part
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let CarrierPhaseDepA = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "CarrierPhaseDepA";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
CarrierPhaseDepA.prototype = Object.create(SBP.prototype);
CarrierPhaseDepA.prototype.messageType = "CarrierPhaseDepA";
CarrierPhaseDepA.prototype.constructor = CarrierPhaseDepA;
CarrierPhaseDepA.prototype.parser = new Parser()
  .endianess('little')
  .int32('i')
  .uint8('f');
CarrierPhaseDepA.prototype.fieldSpec = [];
CarrierPhaseDepA.prototype.fieldSpec.push(['i', 'writeInt32LE', 4]);
CarrierPhaseDepA.prototype.fieldSpec.push(['f', 'writeUInt8', 1]);

/**
 * SBP class for message fragment PackedObsContentDepA
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field P number (unsigned 32-bit int, 4 bytes) Pseudorange observation
 * @field L CarrierPhaseDepA Carrier phase observation with opposite sign from typical convention
 * @field cn0 number (unsigned 8-bit int, 1 byte) Carrier-to-Noise density
 * @field lock number (unsigned 16-bit int, 2 bytes) Lock indicator. This value changes whenever a satellite signal has lost and
 *   regained lock, indicating that the carrier phase ambiguity may have changed.
 * @field prn number (unsigned 8-bit int, 1 byte) PRN-1 identifier of the satellite signal
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let PackedObsContentDepA = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "PackedObsContentDepA";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
PackedObsContentDepA.prototype = Object.create(SBP.prototype);
PackedObsContentDepA.prototype.messageType = "PackedObsContentDepA";
PackedObsContentDepA.prototype.constructor = PackedObsContentDepA;
PackedObsContentDepA.prototype.parser = new Parser()
  .endianess('little')
  .uint32('P')
  .nest('L', { type: CarrierPhaseDepA.prototype.parser })
  .uint8('cn0')
  .uint16('lock')
  .uint8('prn');
PackedObsContentDepA.prototype.fieldSpec = [];
PackedObsContentDepA.prototype.fieldSpec.push(['P', 'writeUInt32LE', 4]);
PackedObsContentDepA.prototype.fieldSpec.push(['L', CarrierPhaseDepA.prototype.fieldSpec]);
PackedObsContentDepA.prototype.fieldSpec.push(['cn0', 'writeUInt8', 1]);
PackedObsContentDepA.prototype.fieldSpec.push(['lock', 'writeUInt16LE', 2]);
PackedObsContentDepA.prototype.fieldSpec.push(['prn', 'writeUInt8', 1]);

/**
 * SBP class for message fragment PackedObsContentDepB
 *
 * Pseudorange and carrier phase observation for a satellite being tracked.
 * Pseudoranges are referenced to a nominal pseudorange.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field P number (unsigned 32-bit int, 4 bytes) Pseudorange observation
 * @field L CarrierPhaseDepA Carrier phase observation with opposite sign from typical convention.
 * @field cn0 number (unsigned 8-bit int, 1 byte) Carrier-to-Noise density
 * @field lock number (unsigned 16-bit int, 2 bytes) Lock indicator. This value changes whenever a satellite signal has lost and
 *   regained lock, indicating that the carrier phase ambiguity may have changed.
 * @field sid GnssSignalDep GNSS signal identifier
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let PackedObsContentDepB = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "PackedObsContentDepB";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
PackedObsContentDepB.prototype = Object.create(SBP.prototype);
PackedObsContentDepB.prototype.messageType = "PackedObsContentDepB";
PackedObsContentDepB.prototype.constructor = PackedObsContentDepB;
PackedObsContentDepB.prototype.parser = new Parser()
  .endianess('little')
  .uint32('P')
  .nest('L', { type: CarrierPhaseDepA.prototype.parser })
  .uint8('cn0')
  .uint16('lock')
  .nest('sid', { type: GnssSignalDep.prototype.parser });
PackedObsContentDepB.prototype.fieldSpec = [];
PackedObsContentDepB.prototype.fieldSpec.push(['P', 'writeUInt32LE', 4]);
PackedObsContentDepB.prototype.fieldSpec.push(['L', CarrierPhaseDepA.prototype.fieldSpec]);
PackedObsContentDepB.prototype.fieldSpec.push(['cn0', 'writeUInt8', 1]);
PackedObsContentDepB.prototype.fieldSpec.push(['lock', 'writeUInt16LE', 2]);
PackedObsContentDepB.prototype.fieldSpec.push(['sid', GnssSignalDep.prototype.fieldSpec]);

/**
 * SBP class for message fragment PackedObsContentDepC
 *
 * Pseudorange and carrier phase observation for a satellite being tracked. The
 * observations are be interoperable with 3rd party receivers and conform with
 * typical RTCMv3 GNSS observations.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field P number (unsigned 32-bit int, 4 bytes) Pseudorange observation
 * @field L CarrierPhase Carrier phase observation with typical sign convention.
 * @field cn0 number (unsigned 8-bit int, 1 byte) Carrier-to-Noise density
 * @field lock number (unsigned 16-bit int, 2 bytes) Lock indicator. This value changes whenever a satellite signal has lost and
 *   regained lock, indicating that the carrier phase ambiguity may have changed.
 * @field sid GnssSignalDep GNSS signal identifier
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let PackedObsContentDepC = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "PackedObsContentDepC";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
PackedObsContentDepC.prototype = Object.create(SBP.prototype);
PackedObsContentDepC.prototype.messageType = "PackedObsContentDepC";
PackedObsContentDepC.prototype.constructor = PackedObsContentDepC;
PackedObsContentDepC.prototype.parser = new Parser()
  .endianess('little')
  .uint32('P')
  .nest('L', { type: CarrierPhase.prototype.parser })
  .uint8('cn0')
  .uint16('lock')
  .nest('sid', { type: GnssSignalDep.prototype.parser });
PackedObsContentDepC.prototype.fieldSpec = [];
PackedObsContentDepC.prototype.fieldSpec.push(['P', 'writeUInt32LE', 4]);
PackedObsContentDepC.prototype.fieldSpec.push(['L', CarrierPhase.prototype.fieldSpec]);
PackedObsContentDepC.prototype.fieldSpec.push(['cn0', 'writeUInt8', 1]);
PackedObsContentDepC.prototype.fieldSpec.push(['lock', 'writeUInt16LE', 2]);
PackedObsContentDepC.prototype.fieldSpec.push(['sid', GnssSignalDep.prototype.fieldSpec]);

/**
 * SBP class for message MSG_OBS_DEP_A (0x0045).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field header ObservationHeaderDep Header of a GPS observation message
 * @field obs array Pseudorange and carrier phase observation for a satellite being tracked.
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgObsDepA = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_OBS_DEP_A";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgObsDepA.prototype = Object.create(SBP.prototype);
MsgObsDepA.prototype.messageType = "MSG_OBS_DEP_A";
MsgObsDepA.prototype.msg_type = 0x0045;
MsgObsDepA.prototype.constructor = MsgObsDepA;
MsgObsDepA.prototype.parser = new Parser()
  .endianess('little')
  .nest('header', { type: ObservationHeaderDep.prototype.parser })
  .array('obs', { type: PackedObsContentDepA.prototype.parser, readUntil: 'eof' });
MsgObsDepA.prototype.fieldSpec = [];
MsgObsDepA.prototype.fieldSpec.push(['header', ObservationHeaderDep.prototype.fieldSpec]);
MsgObsDepA.prototype.fieldSpec.push(['obs', 'array', PackedObsContentDepA.prototype.fieldSpec, function () { return this.fields.array.length; }, null]);

/**
 * SBP class for message MSG_OBS_DEP_B (0x0043).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field header ObservationHeaderDep Header of a GPS observation message
 * @field obs array Pseudorange and carrier phase observation for a satellite being tracked.
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgObsDepB = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_OBS_DEP_B";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgObsDepB.prototype = Object.create(SBP.prototype);
MsgObsDepB.prototype.messageType = "MSG_OBS_DEP_B";
MsgObsDepB.prototype.msg_type = 0x0043;
MsgObsDepB.prototype.constructor = MsgObsDepB;
MsgObsDepB.prototype.parser = new Parser()
  .endianess('little')
  .nest('header', { type: ObservationHeaderDep.prototype.parser })
  .array('obs', { type: PackedObsContentDepB.prototype.parser, readUntil: 'eof' });
MsgObsDepB.prototype.fieldSpec = [];
MsgObsDepB.prototype.fieldSpec.push(['header', ObservationHeaderDep.prototype.fieldSpec]);
MsgObsDepB.prototype.fieldSpec.push(['obs', 'array', PackedObsContentDepB.prototype.fieldSpec, function () { return this.fields.array.length; }, null]);

/**
 * SBP class for message MSG_OBS_DEP_C (0x0049).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field header ObservationHeaderDep Header of a GPS observation message
 * @field obs array Pseudorange and carrier phase observation for a satellite being tracked.
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgObsDepC = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_OBS_DEP_C";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgObsDepC.prototype = Object.create(SBP.prototype);
MsgObsDepC.prototype.messageType = "MSG_OBS_DEP_C";
MsgObsDepC.prototype.msg_type = 0x0049;
MsgObsDepC.prototype.constructor = MsgObsDepC;
MsgObsDepC.prototype.parser = new Parser()
  .endianess('little')
  .nest('header', { type: ObservationHeaderDep.prototype.parser })
  .array('obs', { type: PackedObsContentDepC.prototype.parser, readUntil: 'eof' });
MsgObsDepC.prototype.fieldSpec = [];
MsgObsDepC.prototype.fieldSpec.push(['header', ObservationHeaderDep.prototype.fieldSpec]);
MsgObsDepC.prototype.fieldSpec.push(['obs', 'array', PackedObsContentDepC.prototype.fieldSpec, function () { return this.fields.array.length; }, null]);

/**
 * SBP class for message MSG_IONO (0x0090).
 *
 * The ionospheric parameters which allow the "L1 only" or "L2 only" user to
 * utilize the ionospheric model for computation of the ionospheric delay. Please
 * see ICD-GPS-200 (Chapter 20.3.3.5.1.7) for more details.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field t_nmct GPSTimeSec Navigation Message Correction Table Validity Time
 * @field a0 number (float, 8 bytes)
 * @field a1 number (float, 8 bytes)
 * @field a2 number (float, 8 bytes)
 * @field a3 number (float, 8 bytes)
 * @field b0 number (float, 8 bytes)
 * @field b1 number (float, 8 bytes)
 * @field b2 number (float, 8 bytes)
 * @field b3 number (float, 8 bytes)
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgIono = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_IONO";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgIono.prototype = Object.create(SBP.prototype);
MsgIono.prototype.messageType = "MSG_IONO";
MsgIono.prototype.msg_type = 0x0090;
MsgIono.prototype.constructor = MsgIono;
MsgIono.prototype.parser = new Parser()
  .endianess('little')
  .nest('t_nmct', { type: GPSTimeSec.prototype.parser })
  .doublele('a0')
  .doublele('a1')
  .doublele('a2')
  .doublele('a3')
  .doublele('b0')
  .doublele('b1')
  .doublele('b2')
  .doublele('b3');
MsgIono.prototype.fieldSpec = [];
MsgIono.prototype.fieldSpec.push(['t_nmct', GPSTimeSec.prototype.fieldSpec]);
MsgIono.prototype.fieldSpec.push(['a0', 'writeDoubleLE', 8]);
MsgIono.prototype.fieldSpec.push(['a1', 'writeDoubleLE', 8]);
MsgIono.prototype.fieldSpec.push(['a2', 'writeDoubleLE', 8]);
MsgIono.prototype.fieldSpec.push(['a3', 'writeDoubleLE', 8]);
MsgIono.prototype.fieldSpec.push(['b0', 'writeDoubleLE', 8]);
MsgIono.prototype.fieldSpec.push(['b1', 'writeDoubleLE', 8]);
MsgIono.prototype.fieldSpec.push(['b2', 'writeDoubleLE', 8]);
MsgIono.prototype.fieldSpec.push(['b3', 'writeDoubleLE', 8]);

/**
 * SBP class for message MSG_SV_CONFIGURATION_GPS_DEP (0x0091).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field t_nmct GPSTimeSec Navigation Message Correction Table Validity Time
 * @field l2c_mask number (unsigned 32-bit int, 4 bytes) L2C capability mask, SV32 bit being MSB, SV1 bit being LSB
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgSvConfigurationGpsDep = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_SV_CONFIGURATION_GPS_DEP";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgSvConfigurationGpsDep.prototype = Object.create(SBP.prototype);
MsgSvConfigurationGpsDep.prototype.messageType = "MSG_SV_CONFIGURATION_GPS_DEP";
MsgSvConfigurationGpsDep.prototype.msg_type = 0x0091;
MsgSvConfigurationGpsDep.prototype.constructor = MsgSvConfigurationGpsDep;
MsgSvConfigurationGpsDep.prototype.parser = new Parser()
  .endianess('little')
  .nest('t_nmct', { type: GPSTimeSec.prototype.parser })
  .uint32('l2c_mask');
MsgSvConfigurationGpsDep.prototype.fieldSpec = [];
MsgSvConfigurationGpsDep.prototype.fieldSpec.push(['t_nmct', GPSTimeSec.prototype.fieldSpec]);
MsgSvConfigurationGpsDep.prototype.fieldSpec.push(['l2c_mask', 'writeUInt32LE', 4]);

/**
 * SBP class for message fragment GnssCapb
 *
 
 * Fields in the SBP payload (`sbp.payload`):
 * @field gps_active number (unsigned 64-bit int, 8 bytes) GPS SV active mask
 * @field gps_l2c number (unsigned 64-bit int, 8 bytes) GPS L2C active mask
 * @field gps_l5 number (unsigned 64-bit int, 8 bytes) GPS L5 active mask
 * @field glo_active number (unsigned 32-bit int, 4 bytes) GLO active mask
 * @field glo_l2of number (unsigned 32-bit int, 4 bytes) GLO L2OF active mask
 * @field glo_l3 number (unsigned 32-bit int, 4 bytes) GLO L3 active mask
 * @field sbas_active number (unsigned 64-bit int, 8 bytes) SBAS active mask (PRNs 120..158, AN 7/62.2.2-18/18 Table B-23,
 *   https://www.caat.or.th/wp-content/uploads/2018/03/SL-2018.18.E-1.pdf)
 * @field sbas_l5 number (unsigned 64-bit int, 8 bytes) SBAS L5 active mask (PRNs 120..158, AN 7/62.2.2-18/18 Table B-23,
 *   https://www.caat.or.th/wp-content/uploads/2018/03/SL-2018.18.E-1.pdf)
 * @field bds_active number (unsigned 64-bit int, 8 bytes) BDS active mask
 * @field bds_d2nav number (unsigned 64-bit int, 8 bytes) BDS D2NAV active mask
 * @field bds_b2 number (unsigned 64-bit int, 8 bytes) BDS B2 active mask
 * @field bds_b2a number (unsigned 64-bit int, 8 bytes) BDS B2A active mask
 * @field qzss_active number (unsigned 32-bit int, 4 bytes) QZSS active mask
 * @field gal_active number (unsigned 64-bit int, 8 bytes) GAL active mask
 * @field gal_e5 number (unsigned 64-bit int, 8 bytes) GAL E5 active mask
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let GnssCapb = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "GnssCapb";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
GnssCapb.prototype = Object.create(SBP.prototype);
GnssCapb.prototype.messageType = "GnssCapb";
GnssCapb.prototype.constructor = GnssCapb;
GnssCapb.prototype.parser = new Parser()
  .endianess('little')
  .uint64('gps_active')
  .uint64('gps_l2c')
  .uint64('gps_l5')
  .uint32('glo_active')
  .uint32('glo_l2of')
  .uint32('glo_l3')
  .uint64('sbas_active')
  .uint64('sbas_l5')
  .uint64('bds_active')
  .uint64('bds_d2nav')
  .uint64('bds_b2')
  .uint64('bds_b2a')
  .uint32('qzss_active')
  .uint64('gal_active')
  .uint64('gal_e5');
GnssCapb.prototype.fieldSpec = [];
GnssCapb.prototype.fieldSpec.push(['gps_active', 'writeUInt64LE', 8]);
GnssCapb.prototype.fieldSpec.push(['gps_l2c', 'writeUInt64LE', 8]);
GnssCapb.prototype.fieldSpec.push(['gps_l5', 'writeUInt64LE', 8]);
GnssCapb.prototype.fieldSpec.push(['glo_active', 'writeUInt32LE', 4]);
GnssCapb.prototype.fieldSpec.push(['glo_l2of', 'writeUInt32LE', 4]);
GnssCapb.prototype.fieldSpec.push(['glo_l3', 'writeUInt32LE', 4]);
GnssCapb.prototype.fieldSpec.push(['sbas_active', 'writeUInt64LE', 8]);
GnssCapb.prototype.fieldSpec.push(['sbas_l5', 'writeUInt64LE', 8]);
GnssCapb.prototype.fieldSpec.push(['bds_active', 'writeUInt64LE', 8]);
GnssCapb.prototype.fieldSpec.push(['bds_d2nav', 'writeUInt64LE', 8]);
GnssCapb.prototype.fieldSpec.push(['bds_b2', 'writeUInt64LE', 8]);
GnssCapb.prototype.fieldSpec.push(['bds_b2a', 'writeUInt64LE', 8]);
GnssCapb.prototype.fieldSpec.push(['qzss_active', 'writeUInt32LE', 4]);
GnssCapb.prototype.fieldSpec.push(['gal_active', 'writeUInt64LE', 8]);
GnssCapb.prototype.fieldSpec.push(['gal_e5', 'writeUInt64LE', 8]);

/**
 * SBP class for message MSG_GNSS_CAPB (0x0096).
 *
 * Bit masks of signal capabilities for each GNSS satellite PRN. Please see ICD-
 * GPS-200 (Chapter 20.3.3.5.1.4) for more details.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field t_nmct GPSTimeSec Navigation Message Correction Table Validity Time
 * @field gc GnssCapb GNSS capabilities masks
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgGnssCapb = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_GNSS_CAPB";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgGnssCapb.prototype = Object.create(SBP.prototype);
MsgGnssCapb.prototype.messageType = "MSG_GNSS_CAPB";
MsgGnssCapb.prototype.msg_type = 0x0096;
MsgGnssCapb.prototype.constructor = MsgGnssCapb;
MsgGnssCapb.prototype.parser = new Parser()
  .endianess('little')
  .nest('t_nmct', { type: GPSTimeSec.prototype.parser })
  .nest('gc', { type: GnssCapb.prototype.parser });
MsgGnssCapb.prototype.fieldSpec = [];
MsgGnssCapb.prototype.fieldSpec.push(['t_nmct', GPSTimeSec.prototype.fieldSpec]);
MsgGnssCapb.prototype.fieldSpec.push(['gc', GnssCapb.prototype.fieldSpec]);

/**
 * SBP class for message MSG_GROUP_DELAY_DEP_A (0x0092).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field t_op GPSTimeDep Data Predict Time of Week
 * @field prn number (unsigned 8-bit int, 1 byte) Satellite number
 * @field valid number (unsigned 8-bit int, 1 byte) bit-field indicating validity of the values, LSB indicating tgd validity etc. 1
 *   = value is valid, 0 = value is not valid.
 * @field tgd number (signed 16-bit int, 2 bytes)
 * @field isc_l1ca number (signed 16-bit int, 2 bytes)
 * @field isc_l2c number (signed 16-bit int, 2 bytes)
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgGroupDelayDepA = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_GROUP_DELAY_DEP_A";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgGroupDelayDepA.prototype = Object.create(SBP.prototype);
MsgGroupDelayDepA.prototype.messageType = "MSG_GROUP_DELAY_DEP_A";
MsgGroupDelayDepA.prototype.msg_type = 0x0092;
MsgGroupDelayDepA.prototype.constructor = MsgGroupDelayDepA;
MsgGroupDelayDepA.prototype.parser = new Parser()
  .endianess('little')
  .nest('t_op', { type: GPSTimeDep.prototype.parser })
  .uint8('prn')
  .uint8('valid')
  .int16('tgd')
  .int16('isc_l1ca')
  .int16('isc_l2c');
MsgGroupDelayDepA.prototype.fieldSpec = [];
MsgGroupDelayDepA.prototype.fieldSpec.push(['t_op', GPSTimeDep.prototype.fieldSpec]);
MsgGroupDelayDepA.prototype.fieldSpec.push(['prn', 'writeUInt8', 1]);
MsgGroupDelayDepA.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
MsgGroupDelayDepA.prototype.fieldSpec.push(['tgd', 'writeInt16LE', 2]);
MsgGroupDelayDepA.prototype.fieldSpec.push(['isc_l1ca', 'writeInt16LE', 2]);
MsgGroupDelayDepA.prototype.fieldSpec.push(['isc_l2c', 'writeInt16LE', 2]);

/**
 * SBP class for message MSG_GROUP_DELAY_DEP_B (0x0093).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field t_op GPSTimeSec Data Predict Time of Week
 * @field sid GnssSignalDep GNSS signal identifier
 * @field valid number (unsigned 8-bit int, 1 byte) bit-field indicating validity of the values, LSB indicating tgd validity etc. 1
 *   = value is valid, 0 = value is not valid.
 * @field tgd number (signed 16-bit int, 2 bytes)
 * @field isc_l1ca number (signed 16-bit int, 2 bytes)
 * @field isc_l2c number (signed 16-bit int, 2 bytes)
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgGroupDelayDepB = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_GROUP_DELAY_DEP_B";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgGroupDelayDepB.prototype = Object.create(SBP.prototype);
MsgGroupDelayDepB.prototype.messageType = "MSG_GROUP_DELAY_DEP_B";
MsgGroupDelayDepB.prototype.msg_type = 0x0093;
MsgGroupDelayDepB.prototype.constructor = MsgGroupDelayDepB;
MsgGroupDelayDepB.prototype.parser = new Parser()
  .endianess('little')
  .nest('t_op', { type: GPSTimeSec.prototype.parser })
  .nest('sid', { type: GnssSignalDep.prototype.parser })
  .uint8('valid')
  .int16('tgd')
  .int16('isc_l1ca')
  .int16('isc_l2c');
MsgGroupDelayDepB.prototype.fieldSpec = [];
MsgGroupDelayDepB.prototype.fieldSpec.push(['t_op', GPSTimeSec.prototype.fieldSpec]);
MsgGroupDelayDepB.prototype.fieldSpec.push(['sid', GnssSignalDep.prototype.fieldSpec]);
MsgGroupDelayDepB.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
MsgGroupDelayDepB.prototype.fieldSpec.push(['tgd', 'writeInt16LE', 2]);
MsgGroupDelayDepB.prototype.fieldSpec.push(['isc_l1ca', 'writeInt16LE', 2]);
MsgGroupDelayDepB.prototype.fieldSpec.push(['isc_l2c', 'writeInt16LE', 2]);

/**
 * SBP class for message MSG_GROUP_DELAY (0x0094).
 *
 * Please see ICD-GPS-200 (30.3.3.3.1.1) for more details.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field t_op GPSTimeSec Data Predict Time of Week
 * @field sid GnssSignal GNSS signal identifier
 * @field valid number (unsigned 8-bit int, 1 byte) bit-field indicating validity of the values, LSB indicating tgd validity etc. 1
 *   = value is valid, 0 = value is not valid.
 * @field tgd number (signed 16-bit int, 2 bytes)
 * @field isc_l1ca number (signed 16-bit int, 2 bytes)
 * @field isc_l2c number (signed 16-bit int, 2 bytes)
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgGroupDelay = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_GROUP_DELAY";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgGroupDelay.prototype = Object.create(SBP.prototype);
MsgGroupDelay.prototype.messageType = "MSG_GROUP_DELAY";
MsgGroupDelay.prototype.msg_type = 0x0094;
MsgGroupDelay.prototype.constructor = MsgGroupDelay;
MsgGroupDelay.prototype.parser = new Parser()
  .endianess('little')
  .nest('t_op', { type: GPSTimeSec.prototype.parser })
  .nest('sid', { type: GnssSignal.prototype.parser })
  .uint8('valid')
  .int16('tgd')
  .int16('isc_l1ca')
  .int16('isc_l2c');
MsgGroupDelay.prototype.fieldSpec = [];
MsgGroupDelay.prototype.fieldSpec.push(['t_op', GPSTimeSec.prototype.fieldSpec]);
MsgGroupDelay.prototype.fieldSpec.push(['sid', GnssSignal.prototype.fieldSpec]);
MsgGroupDelay.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
MsgGroupDelay.prototype.fieldSpec.push(['tgd', 'writeInt16LE', 2]);
MsgGroupDelay.prototype.fieldSpec.push(['isc_l1ca', 'writeInt16LE', 2]);
MsgGroupDelay.prototype.fieldSpec.push(['isc_l2c', 'writeInt16LE', 2]);

/**
 * SBP class for message MSG_GPS_CNAV_MT30 (0x0098).
 *
 * The decoded content of one GPS civil navigation (CNAV) message of type 30
 * (clock, ionosphere and group delay), broadcast on L2C (IS-GPS-200N Figure 30-3)
 * or on L5 (IS-GPS-705J Figure 20-3). This message is for GPS satellites only. A
 * decoder sends one message for each type 30 message that it receives, with no
 * data from other message types. MSG_GROUP_DELAY carries T_GD, ISC_L1CA and
 * ISC_L2C of the same message type in broadcast units; this message carries the
 * full content of the message type. Each value is the broadcast value multiplied
 * by the scale factor of the ICD, with no loss of resolution: each float field
 * holds a broadcast value of at most 24 significant bits, which a float keeps
 * exactly. The SV clock correction uses the algorithm of IS-GPS-200N 20.3.3.3.3.1
 * with the parameters of 30.3.3.2 (Table 30-III). The group delay parameters are
 * those of IS-GPS-200N 30.3.3.3.1.1 (Table 30-IV) and IS-GPS-705J 20.3.3.3.1.2
 * (Table 20-IV), with the sign as broadcast: a single-frequency user of signal x
 * corrects the SV code phase offset t_SV by subtracting T_GD and adding ISC_x (IS-
 * GPS-200N 30.3.3.3.1.1.1, IS-GPS-705J 20.3.3.3.1.2.1). The ionospheric parameters
 * are those of the single-frequency model of IS-GPS-200N 20.3.3.5.2.5, with the
 * scale factors of Table 20-X (30.3.3.3.1.2).
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field sid GnssSignal Satellite PRN and the signal that carried the message, for example GPS L2CM or
 *   GPS L5I
 * @field t_msg GPSTimeSec Transmission time of the start of this message, in GPS time. The message TOW
 *   count times 6 s gives the start of the next message (IS-GPS-200N 30.3.3, IS-
 *   GPS-705J 20.3.3), thus t_msg is the TOW count times 6 s, minus 12 s on L2C (CM)
 *   and minus 6 s on L5. Message type 30 has no full week number, thus the week
 *   comes from the time of reception; a result before the start of the week is in
 *   the previous week.
 * @field flags number (unsigned 8-bit int, 1 byte) Status flags of the message
 * @field top GPSTimeSec CEI data sequence propagation time (IS-GPS-200N 30.3.3.2.1.2). The week is the
 *   broadcast 8-bit week number WN_OP (30.3.3.3.1.3) extended to a full week number:
 *   the latest week, not after the week of t_msg, with these 8 LSBs. A top after
 *   t_msg shows that the broadcast data are not consistent.
 * @field ura_ned0 number (signed 8-bit int, 1 byte) Non-elevation-dependent accuracy index URA_NED0, -16 to 15 (IS-GPS-200N
 *   30.3.3.2.4)
 * @field ura_ned1 number (unsigned 8-bit int, 1 byte) Non-elevation-dependent accuracy change index URA_NED1, 0 to 7 (IS-GPS-200N
 *   30.3.3.2.4)
 * @field ura_ned2 number (unsigned 8-bit int, 1 byte) Non-elevation-dependent accuracy change rate index URA_NED2, 0 to 7 (IS-GPS-200N
 *   30.3.3.2.4)
 * @field toc GPSTimeSec Clock data reference time (IS-GPS-200N 30.3.3.2.1.1). The week puts toc within
 *   half a week of t_msg.
 * @field af0 number (float, 8 bytes) SV clock bias correction coefficient. This field is a double because the 26-bit
 *   broadcast value does not fit in a float.
 * @field af1 number (float, 4 bytes) SV clock drift correction coefficient
 * @field af2 number (float, 4 bytes) SV clock drift rate correction coefficient
 * @field tgd number (float, 4 bytes) Group delay differential T_GD between L1 P(Y) and L2 P(Y)
 * @field isc_l1ca number (float, 4 bytes) Inter-signal correction between L1 P(Y) and L1 C/A
 * @field isc_l2c number (float, 4 bytes) Inter-signal correction between L1 P(Y) and L2C
 * @field isc_l5i5 number (float, 4 bytes) Inter-signal correction between L1 P(Y) and L5 I5
 * @field isc_l5q5 number (float, 4 bytes) Inter-signal correction between L1 P(Y) and L5 Q5
 * @field gd_valid number (unsigned 8-bit int, 1 byte) Validity of the group delay fields. A bit is 1 when the decoder decoded the
 *   field and the value is usable. IS-GPS-200N and IS-GPS-705J define no broadcast
 *   value that marks a group delay as not available, and a broadcast 0 is a valid
 *   value: block IIR-M satellites, which have no L5 signal, broadcast 0 for ISC_L5I5
 *   and ISC_L5Q5. Earlier revisions of these ICDs defined the bit string
 *   1000000000000 as a group delay value that is not available. A decoder clears the
 *   bit of a field that holds this bit string. When a bit is 0, the field is 0.
 * @field alpha0 number (float, 4 bytes) Ionospheric parameter alpha_0
 * @field alpha1 number (float, 4 bytes) Ionospheric parameter alpha_1
 * @field alpha2 number (float, 4 bytes) Ionospheric parameter alpha_2
 * @field alpha3 number (float, 4 bytes) Ionospheric parameter alpha_3
 * @field beta0 number (float, 4 bytes) Ionospheric parameter beta_0
 * @field beta1 number (float, 4 bytes) Ionospheric parameter beta_1
 * @field beta2 number (float, 4 bytes) Ionospheric parameter beta_2
 * @field beta3 number (float, 4 bytes) Ionospheric parameter beta_3
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgGpsCnavMt30 = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_GPS_CNAV_MT30";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgGpsCnavMt30.prototype = Object.create(SBP.prototype);
MsgGpsCnavMt30.prototype.messageType = "MSG_GPS_CNAV_MT30";
MsgGpsCnavMt30.prototype.msg_type = 0x0098;
MsgGpsCnavMt30.prototype.constructor = MsgGpsCnavMt30;
MsgGpsCnavMt30.prototype.parser = new Parser()
  .endianess('little')
  .nest('sid', { type: GnssSignal.prototype.parser })
  .nest('t_msg', { type: GPSTimeSec.prototype.parser })
  .uint8('flags')
  .nest('top', { type: GPSTimeSec.prototype.parser })
  .int8('ura_ned0')
  .uint8('ura_ned1')
  .uint8('ura_ned2')
  .nest('toc', { type: GPSTimeSec.prototype.parser })
  .doublele('af0')
  .floatle('af1')
  .floatle('af2')
  .floatle('tgd')
  .floatle('isc_l1ca')
  .floatle('isc_l2c')
  .floatle('isc_l5i5')
  .floatle('isc_l5q5')
  .uint8('gd_valid')
  .floatle('alpha0')
  .floatle('alpha1')
  .floatle('alpha2')
  .floatle('alpha3')
  .floatle('beta0')
  .floatle('beta1')
  .floatle('beta2')
  .floatle('beta3');
MsgGpsCnavMt30.prototype.fieldSpec = [];
MsgGpsCnavMt30.prototype.fieldSpec.push(['sid', GnssSignal.prototype.fieldSpec]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['t_msg', GPSTimeSec.prototype.fieldSpec]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['flags', 'writeUInt8', 1]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['top', GPSTimeSec.prototype.fieldSpec]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['ura_ned0', 'writeInt8', 1]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['ura_ned1', 'writeUInt8', 1]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['ura_ned2', 'writeUInt8', 1]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['toc', GPSTimeSec.prototype.fieldSpec]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['af1', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['af2', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['tgd', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['isc_l1ca', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['isc_l2c', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['isc_l5i5', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['isc_l5q5', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['gd_valid', 'writeUInt8', 1]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['alpha0', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['alpha1', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['alpha2', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['alpha3', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['beta0', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['beta1', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['beta2', 'writeFloatLE', 4]);
MsgGpsCnavMt30.prototype.fieldSpec.push(['beta3', 'writeFloatLE', 4]);

/**
 * SBP class for message MSG_BDS_BCNAV2_MT30 (0x009A).
 *
 * The decoded content of one BeiDou B-CNAV2 message of type 30, broadcast on the
 * B2a data component (BDS-SIS-ICD-B2a-1.0 Figure 6-5). A decoder sends one message
 * for each type 30 message that it receives, with no data from other message
 * types. Each value is the broadcast value multiplied by the scale factor of the
 * ICD, with no loss of resolution: each float field holds a broadcast value of at
 * most 24 significant bits, which a float keeps exactly. All times are GPS time
 * (BDT plus 14 s, with GPS week numbers), as in MSG_EPHEMERIS_BDS. The clock
 * correction uses the algorithm of section 7.5.2 with the parameters of Table 7-5.
 * The clock correction includes the group delay of the B3I signal. The group delay
 * parameters (section 7.6, Table 7-6) give the B1C and B2a signals relative to
 * B3I, with the sign as broadcast: a single-frequency user corrects the satellite
 * code phase offset t_SV by subtracting TGD_B2ap on the B2a pilot component, and
 * by subtracting TGD_B2ap and ISC_B2ad on the B2a data component (equations 7-4
 * and 7-5). A single-frequency user of the B1C pilot component subtracts TGD_B1Cp
 * (BDS-SIS-ICD-B1C-1.0 section 7.6.2). This sign convention is not the same as for
 * GPS. ISC_B1Cd is not in this message: only B-CNAV1 carries it. The ionospheric
 * parameters are those of the BeiDou Global Ionospheric delay correction Model
 * (BDGIM), section 7.8 (Table 7-10).
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field sid GnssSignal Satellite PRN and the signal that carried the message, for example the B2a data
 *   component
 * @field t_msg GPSTimeSec Transmission time of the start of this message, in GPS time. The message SOW
 *   times 3 s gives the start of this message in BDT (section 7.3), thus t_msg is
 *   SOW times 3 s plus 14 s. Message type 30 has no week number, thus the week comes
 *   from the time of reception; a result after the end of the week is in the next
 *   week.
 * @field health number (unsigned 8-bit int, 1 byte) Satellite health status (section 7.14, Table 7-22)
 * @field integrity number (unsigned 8-bit int, 1 byte) Satellite integrity status flags of the B2a and B1C signals (section 7.15, Table
 *   7-23)
 * @field sismai number (unsigned 8-bit int, 1 byte) Signal in space monitoring accuracy index SISMAI, 0 to 15 (section 7.17)
 * @field toc GPSTimeSec Clock correction parameters reference time (section 7.5.1), in GPS time. The
 *   week puts toc within half a week of t_msg.
 * @field a0 number (float, 4 bytes) Satellite clock time bias correction coefficient
 * @field a1 number (float, 4 bytes) Satellite clock time drift correction coefficient
 * @field a2 number (float, 4 bytes) Satellite clock time drift rate correction coefficient
 * @field iodc number (unsigned 16-bit int, 2 bytes) Issue of data, clock, 0 to 1023 (section 7.4.2)
 * @field tgd_b2ap number (float, 4 bytes) Group delay differential between the B2a pilot component and B3I
 * @field isc_b2ad number (float, 4 bytes) Group delay differential between the B2a data and pilot components
 * @field tgd_b1cp number (float, 4 bytes) Group delay differential between the B1C pilot component and B3I
 * @field gd_valid number (unsigned 8-bit int, 1 byte) Validity of the group delay fields. A bit is 1 when the decoder decoded the
 *   field and the value is usable. BDS-SIS-ICD-B2a-1.0 defines no broadcast value
 *   that marks a group delay as not available, and a broadcast 0 is a valid value.
 *   When a bit is 0, the field is 0.
 * @field alpha1 number (float, 4 bytes) BDGIM parameter alpha_1
 * @field alpha2 number (float, 4 bytes) BDGIM parameter alpha_2
 * @field alpha3 number (float, 4 bytes) BDGIM parameter alpha_3
 * @field alpha4 number (float, 4 bytes) BDGIM parameter alpha_4
 * @field alpha5 number (float, 4 bytes) BDGIM parameter alpha_5. The scale factor of the ICD for this parameter is
 *   negative (-2^-3).
 * @field alpha6 number (float, 4 bytes) BDGIM parameter alpha_6
 * @field alpha7 number (float, 4 bytes) BDGIM parameter alpha_7
 * @field alpha8 number (float, 4 bytes) BDGIM parameter alpha_8
 * @field alpha9 number (float, 4 bytes) BDGIM parameter alpha_9
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgBdsBcnav2Mt30 = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_BDS_BCNAV2_MT30";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgBdsBcnav2Mt30.prototype = Object.create(SBP.prototype);
MsgBdsBcnav2Mt30.prototype.messageType = "MSG_BDS_BCNAV2_MT30";
MsgBdsBcnav2Mt30.prototype.msg_type = 0x009A;
MsgBdsBcnav2Mt30.prototype.constructor = MsgBdsBcnav2Mt30;
MsgBdsBcnav2Mt30.prototype.parser = new Parser()
  .endianess('little')
  .nest('sid', { type: GnssSignal.prototype.parser })
  .nest('t_msg', { type: GPSTimeSec.prototype.parser })
  .uint8('health')
  .uint8('integrity')
  .uint8('sismai')
  .nest('toc', { type: GPSTimeSec.prototype.parser })
  .floatle('a0')
  .floatle('a1')
  .floatle('a2')
  .uint16('iodc')
  .floatle('tgd_b2ap')
  .floatle('isc_b2ad')
  .floatle('tgd_b1cp')
  .uint8('gd_valid')
  .floatle('alpha1')
  .floatle('alpha2')
  .floatle('alpha3')
  .floatle('alpha4')
  .floatle('alpha5')
  .floatle('alpha6')
  .floatle('alpha7')
  .floatle('alpha8')
  .floatle('alpha9');
MsgBdsBcnav2Mt30.prototype.fieldSpec = [];
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['sid', GnssSignal.prototype.fieldSpec]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['t_msg', GPSTimeSec.prototype.fieldSpec]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['health', 'writeUInt8', 1]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['integrity', 'writeUInt8', 1]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['sismai', 'writeUInt8', 1]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['toc', GPSTimeSec.prototype.fieldSpec]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['a0', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['a1', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['a2', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['iodc', 'writeUInt16LE', 2]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['tgd_b2ap', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['isc_b2ad', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['tgd_b1cp', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['gd_valid', 'writeUInt8', 1]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['alpha1', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['alpha2', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['alpha3', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['alpha4', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['alpha5', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['alpha6', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['alpha7', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['alpha8', 'writeFloatLE', 4]);
MsgBdsBcnav2Mt30.prototype.fieldSpec.push(['alpha9', 'writeFloatLE', 4]);

/**
 * SBP class for message fragment AlmanacCommonContent
 *
 
 * Fields in the SBP payload (`sbp.payload`):
 * @field sid GnssSignal GNSS signal identifier
 * @field toa GPSTimeSec Reference time of almanac
 * @field ura number (float, 8 bytes) User Range Accuracy
 * @field fit_interval number (unsigned 32-bit int, 4 bytes) Curve fit interval
 * @field valid number (unsigned 8-bit int, 1 byte) Status of almanac, 1 = valid, 0 = invalid
 * @field health_bits number (unsigned 8-bit int, 1 byte) Satellite health status for GPS:   - bits 5-7: NAV data health status. See IS-
 *   GPS-200H     Table 20-VII: NAV Data Health Indications.   - bits 0-4: Signal
 *   health status. See IS-GPS-200H     Table 20-VIII. Codes for Health of SV Signal
 *   Components.  Satellite health status for GLO (see GLO ICD 5.1 table 5.1 for
 *   details):   - bit 0: C(n), "unhealthy" flag that is transmitted within     non-
 *   immediate data and indicates overall constellation status     at the moment of
 *   almanac uploading.     '0' indicates malfunction of n-satellite.     '1'
 *   indicates that n-satellite is operational.   - bit 1: Bn(ln), '0' indicates the
 *   satellite is operational     and suitable for navigation.
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let AlmanacCommonContent = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "AlmanacCommonContent";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
AlmanacCommonContent.prototype = Object.create(SBP.prototype);
AlmanacCommonContent.prototype.messageType = "AlmanacCommonContent";
AlmanacCommonContent.prototype.constructor = AlmanacCommonContent;
AlmanacCommonContent.prototype.parser = new Parser()
  .endianess('little')
  .nest('sid', { type: GnssSignal.prototype.parser })
  .nest('toa', { type: GPSTimeSec.prototype.parser })
  .doublele('ura')
  .uint32('fit_interval')
  .uint8('valid')
  .uint8('health_bits');
AlmanacCommonContent.prototype.fieldSpec = [];
AlmanacCommonContent.prototype.fieldSpec.push(['sid', GnssSignal.prototype.fieldSpec]);
AlmanacCommonContent.prototype.fieldSpec.push(['toa', GPSTimeSec.prototype.fieldSpec]);
AlmanacCommonContent.prototype.fieldSpec.push(['ura', 'writeDoubleLE', 8]);
AlmanacCommonContent.prototype.fieldSpec.push(['fit_interval', 'writeUInt32LE', 4]);
AlmanacCommonContent.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
AlmanacCommonContent.prototype.fieldSpec.push(['health_bits', 'writeUInt8', 1]);

/**
 * SBP class for message fragment AlmanacCommonContentDep
 *
 
 * Fields in the SBP payload (`sbp.payload`):
 * @field sid GnssSignalDep GNSS signal identifier
 * @field toa GPSTimeSec Reference time of almanac
 * @field ura number (float, 8 bytes) User Range Accuracy
 * @field fit_interval number (unsigned 32-bit int, 4 bytes) Curve fit interval
 * @field valid number (unsigned 8-bit int, 1 byte) Status of almanac, 1 = valid, 0 = invalid
 * @field health_bits number (unsigned 8-bit int, 1 byte) Satellite health status for GPS:   - bits 5-7: NAV data health status. See IS-
 *   GPS-200H     Table 20-VII: NAV Data Health Indications.   - bits 0-4: Signal
 *   health status. See IS-GPS-200H     Table 20-VIII. Codes for Health of SV Signal
 *   Components.  Satellite health status for GLO (see GLO ICD 5.1 table 5.1 for
 *   details):   - bit 0: C(n), "unhealthy" flag that is transmitted within     non-
 *   immediate data and indicates overall constellation status     at the moment of
 *   almanac uploading.     '0' indicates malfunction of n-satellite.     '1'
 *   indicates that n-satellite is operational.   - bit 1: Bn(ln), '0' indicates the
 *   satellite is operational     and suitable for navigation.
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let AlmanacCommonContentDep = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "AlmanacCommonContentDep";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
AlmanacCommonContentDep.prototype = Object.create(SBP.prototype);
AlmanacCommonContentDep.prototype.messageType = "AlmanacCommonContentDep";
AlmanacCommonContentDep.prototype.constructor = AlmanacCommonContentDep;
AlmanacCommonContentDep.prototype.parser = new Parser()
  .endianess('little')
  .nest('sid', { type: GnssSignalDep.prototype.parser })
  .nest('toa', { type: GPSTimeSec.prototype.parser })
  .doublele('ura')
  .uint32('fit_interval')
  .uint8('valid')
  .uint8('health_bits');
AlmanacCommonContentDep.prototype.fieldSpec = [];
AlmanacCommonContentDep.prototype.fieldSpec.push(['sid', GnssSignalDep.prototype.fieldSpec]);
AlmanacCommonContentDep.prototype.fieldSpec.push(['toa', GPSTimeSec.prototype.fieldSpec]);
AlmanacCommonContentDep.prototype.fieldSpec.push(['ura', 'writeDoubleLE', 8]);
AlmanacCommonContentDep.prototype.fieldSpec.push(['fit_interval', 'writeUInt32LE', 4]);
AlmanacCommonContentDep.prototype.fieldSpec.push(['valid', 'writeUInt8', 1]);
AlmanacCommonContentDep.prototype.fieldSpec.push(['health_bits', 'writeUInt8', 1]);

/**
 * SBP class for message MSG_ALMANAC_GPS_DEP (0x0070).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common AlmanacCommonContentDep Values common for all almanac types
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field af0 number (float, 8 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 8 bytes) Polynomial clock correction coefficient (clock drift)
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgAlmanacGpsDep = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_ALMANAC_GPS_DEP";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgAlmanacGpsDep.prototype = Object.create(SBP.prototype);
MsgAlmanacGpsDep.prototype.messageType = "MSG_ALMANAC_GPS_DEP";
MsgAlmanacGpsDep.prototype.msg_type = 0x0070;
MsgAlmanacGpsDep.prototype.constructor = MsgAlmanacGpsDep;
MsgAlmanacGpsDep.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: AlmanacCommonContentDep.prototype.parser })
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('af0')
  .doublele('af1');
MsgAlmanacGpsDep.prototype.fieldSpec = [];
MsgAlmanacGpsDep.prototype.fieldSpec.push(['common', AlmanacCommonContentDep.prototype.fieldSpec]);
MsgAlmanacGpsDep.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgAlmanacGpsDep.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgAlmanacGpsDep.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgAlmanacGpsDep.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgAlmanacGpsDep.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgAlmanacGpsDep.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgAlmanacGpsDep.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgAlmanacGpsDep.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgAlmanacGpsDep.prototype.fieldSpec.push(['af1', 'writeDoubleLE', 8]);

/**
 * SBP class for message MSG_ALMANAC_GPS (0x0072).
 *
 * The almanac message returns a set of satellite orbit parameters. Almanac data is
 * not very precise and is considered valid for up to several months. Please see
 * the Navstar GPS Space Segment/Navigation user interfaces (ICD-GPS-200, Chapter
 * 20.3.3.5.1.2 Almanac Data) for more details.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common AlmanacCommonContent Values common for all almanac types
 * @field m0 number (float, 8 bytes) Mean anomaly at reference time
 * @field ecc number (float, 8 bytes) Eccentricity of satellite orbit
 * @field sqrta number (float, 8 bytes) Square root of the semi-major axis of orbit
 * @field omega0 number (float, 8 bytes) Longitude of ascending node of orbit plane at weekly epoch
 * @field omegadot number (float, 8 bytes) Rate of right ascension
 * @field w number (float, 8 bytes) Argument of perigee
 * @field inc number (float, 8 bytes) Inclination
 * @field af0 number (float, 8 bytes) Polynomial clock correction coefficient (clock bias)
 * @field af1 number (float, 8 bytes) Polynomial clock correction coefficient (clock drift)
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgAlmanacGps = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_ALMANAC_GPS";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgAlmanacGps.prototype = Object.create(SBP.prototype);
MsgAlmanacGps.prototype.messageType = "MSG_ALMANAC_GPS";
MsgAlmanacGps.prototype.msg_type = 0x0072;
MsgAlmanacGps.prototype.constructor = MsgAlmanacGps;
MsgAlmanacGps.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: AlmanacCommonContent.prototype.parser })
  .doublele('m0')
  .doublele('ecc')
  .doublele('sqrta')
  .doublele('omega0')
  .doublele('omegadot')
  .doublele('w')
  .doublele('inc')
  .doublele('af0')
  .doublele('af1');
MsgAlmanacGps.prototype.fieldSpec = [];
MsgAlmanacGps.prototype.fieldSpec.push(['common', AlmanacCommonContent.prototype.fieldSpec]);
MsgAlmanacGps.prototype.fieldSpec.push(['m0', 'writeDoubleLE', 8]);
MsgAlmanacGps.prototype.fieldSpec.push(['ecc', 'writeDoubleLE', 8]);
MsgAlmanacGps.prototype.fieldSpec.push(['sqrta', 'writeDoubleLE', 8]);
MsgAlmanacGps.prototype.fieldSpec.push(['omega0', 'writeDoubleLE', 8]);
MsgAlmanacGps.prototype.fieldSpec.push(['omegadot', 'writeDoubleLE', 8]);
MsgAlmanacGps.prototype.fieldSpec.push(['w', 'writeDoubleLE', 8]);
MsgAlmanacGps.prototype.fieldSpec.push(['inc', 'writeDoubleLE', 8]);
MsgAlmanacGps.prototype.fieldSpec.push(['af0', 'writeDoubleLE', 8]);
MsgAlmanacGps.prototype.fieldSpec.push(['af1', 'writeDoubleLE', 8]);

/**
 * SBP class for message MSG_ALMANAC_GLO_DEP (0x0071).
 *
 * Deprecated.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common AlmanacCommonContentDep Values common for all almanac types
 * @field lambda_na number (float, 8 bytes) Longitude of the first ascending node of the orbit in PZ-90.02 coordinate system
 * @field t_lambda_na number (float, 8 bytes) Time of the first ascending node passage
 * @field i number (float, 8 bytes) Value of inclination at instant of t_lambda
 * @field t number (float, 8 bytes) Value of Draconian period at instant of t_lambda
 * @field t_dot number (float, 8 bytes) Rate of change of the Draconian period
 * @field epsilon number (float, 8 bytes) Eccentricity at instant of t_lambda
 * @field omega number (float, 8 bytes) Argument of perigee at instant of t_lambda
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgAlmanacGloDep = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_ALMANAC_GLO_DEP";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgAlmanacGloDep.prototype = Object.create(SBP.prototype);
MsgAlmanacGloDep.prototype.messageType = "MSG_ALMANAC_GLO_DEP";
MsgAlmanacGloDep.prototype.msg_type = 0x0071;
MsgAlmanacGloDep.prototype.constructor = MsgAlmanacGloDep;
MsgAlmanacGloDep.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: AlmanacCommonContentDep.prototype.parser })
  .doublele('lambda_na')
  .doublele('t_lambda_na')
  .doublele('i')
  .doublele('t')
  .doublele('t_dot')
  .doublele('epsilon')
  .doublele('omega');
MsgAlmanacGloDep.prototype.fieldSpec = [];
MsgAlmanacGloDep.prototype.fieldSpec.push(['common', AlmanacCommonContentDep.prototype.fieldSpec]);
MsgAlmanacGloDep.prototype.fieldSpec.push(['lambda_na', 'writeDoubleLE', 8]);
MsgAlmanacGloDep.prototype.fieldSpec.push(['t_lambda_na', 'writeDoubleLE', 8]);
MsgAlmanacGloDep.prototype.fieldSpec.push(['i', 'writeDoubleLE', 8]);
MsgAlmanacGloDep.prototype.fieldSpec.push(['t', 'writeDoubleLE', 8]);
MsgAlmanacGloDep.prototype.fieldSpec.push(['t_dot', 'writeDoubleLE', 8]);
MsgAlmanacGloDep.prototype.fieldSpec.push(['epsilon', 'writeDoubleLE', 8]);
MsgAlmanacGloDep.prototype.fieldSpec.push(['omega', 'writeDoubleLE', 8]);

/**
 * SBP class for message MSG_ALMANAC_GLO (0x0073).
 *
 * The almanac message returns a set of satellite orbit parameters. Almanac data is
 * not very precise and is considered valid for up to several months. Please see
 * the GLO ICD 5.1 "Chapter 4.5 Non-immediate information and almanac" for details.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field common AlmanacCommonContent Values common for all almanac types
 * @field lambda_na number (float, 8 bytes) Longitude of the first ascending node of the orbit in PZ-90.02 coordinate system
 * @field t_lambda_na number (float, 8 bytes) Time of the first ascending node passage
 * @field i number (float, 8 bytes) Value of inclination at instant of t_lambda
 * @field t number (float, 8 bytes) Value of Draconian period at instant of t_lambda
 * @field t_dot number (float, 8 bytes) Rate of change of the Draconian period
 * @field epsilon number (float, 8 bytes) Eccentricity at instant of t_lambda
 * @field omega number (float, 8 bytes) Argument of perigee at instant of t_lambda
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgAlmanacGlo = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_ALMANAC_GLO";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgAlmanacGlo.prototype = Object.create(SBP.prototype);
MsgAlmanacGlo.prototype.messageType = "MSG_ALMANAC_GLO";
MsgAlmanacGlo.prototype.msg_type = 0x0073;
MsgAlmanacGlo.prototype.constructor = MsgAlmanacGlo;
MsgAlmanacGlo.prototype.parser = new Parser()
  .endianess('little')
  .nest('common', { type: AlmanacCommonContent.prototype.parser })
  .doublele('lambda_na')
  .doublele('t_lambda_na')
  .doublele('i')
  .doublele('t')
  .doublele('t_dot')
  .doublele('epsilon')
  .doublele('omega');
MsgAlmanacGlo.prototype.fieldSpec = [];
MsgAlmanacGlo.prototype.fieldSpec.push(['common', AlmanacCommonContent.prototype.fieldSpec]);
MsgAlmanacGlo.prototype.fieldSpec.push(['lambda_na', 'writeDoubleLE', 8]);
MsgAlmanacGlo.prototype.fieldSpec.push(['t_lambda_na', 'writeDoubleLE', 8]);
MsgAlmanacGlo.prototype.fieldSpec.push(['i', 'writeDoubleLE', 8]);
MsgAlmanacGlo.prototype.fieldSpec.push(['t', 'writeDoubleLE', 8]);
MsgAlmanacGlo.prototype.fieldSpec.push(['t_dot', 'writeDoubleLE', 8]);
MsgAlmanacGlo.prototype.fieldSpec.push(['epsilon', 'writeDoubleLE', 8]);
MsgAlmanacGlo.prototype.fieldSpec.push(['omega', 'writeDoubleLE', 8]);

/**
 * SBP class for message MSG_GLO_BIASES (0x0075).
 *
 * The GLONASS L1/L2 Code-Phase biases allows to perform GPS+GLONASS integer
 * ambiguity resolution for baselines with mixed receiver types (e.g. receiver of
 * different manufacturers).
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field mask number (unsigned 8-bit int, 1 byte) GLONASS FDMA signals mask
 * @field l1ca_bias number (signed 16-bit int, 2 bytes) GLONASS L1 C/A Code-Phase Bias
 * @field l1p_bias number (signed 16-bit int, 2 bytes) GLONASS L1 P Code-Phase Bias
 * @field l2ca_bias number (signed 16-bit int, 2 bytes) GLONASS L2 C/A Code-Phase Bias
 * @field l2p_bias number (signed 16-bit int, 2 bytes) GLONASS L2 P Code-Phase Bias
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgGloBiases = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_GLO_BIASES";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgGloBiases.prototype = Object.create(SBP.prototype);
MsgGloBiases.prototype.messageType = "MSG_GLO_BIASES";
MsgGloBiases.prototype.msg_type = 0x0075;
MsgGloBiases.prototype.constructor = MsgGloBiases;
MsgGloBiases.prototype.parser = new Parser()
  .endianess('little')
  .uint8('mask')
  .int16('l1ca_bias')
  .int16('l1p_bias')
  .int16('l2ca_bias')
  .int16('l2p_bias');
MsgGloBiases.prototype.fieldSpec = [];
MsgGloBiases.prototype.fieldSpec.push(['mask', 'writeUInt8', 1]);
MsgGloBiases.prototype.fieldSpec.push(['l1ca_bias', 'writeInt16LE', 2]);
MsgGloBiases.prototype.fieldSpec.push(['l1p_bias', 'writeInt16LE', 2]);
MsgGloBiases.prototype.fieldSpec.push(['l2ca_bias', 'writeInt16LE', 2]);
MsgGloBiases.prototype.fieldSpec.push(['l2p_bias', 'writeInt16LE', 2]);

/**
 * SBP class for message fragment SvAzEl
 *
 * Satellite azimuth and elevation.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field sid GnssSignal GNSS signal identifier
 * @field az number (unsigned 8-bit int, 1 byte) Azimuth angle (range 0..179)
 * @field el number (signed 8-bit int, 1 byte) Elevation angle (range -90..90)
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let SvAzEl = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "SvAzEl";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
SvAzEl.prototype = Object.create(SBP.prototype);
SvAzEl.prototype.messageType = "SvAzEl";
SvAzEl.prototype.constructor = SvAzEl;
SvAzEl.prototype.parser = new Parser()
  .endianess('little')
  .nest('sid', { type: GnssSignal.prototype.parser })
  .uint8('az')
  .int8('el');
SvAzEl.prototype.fieldSpec = [];
SvAzEl.prototype.fieldSpec.push(['sid', GnssSignal.prototype.fieldSpec]);
SvAzEl.prototype.fieldSpec.push(['az', 'writeUInt8', 1]);
SvAzEl.prototype.fieldSpec.push(['el', 'writeInt8', 1]);

/**
 * SBP class for message MSG_SV_AZ_EL (0x0097).
 *
 * Azimuth and elevation angles of all the visible satellites that the device does
 * have ephemeris or almanac for.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field azel array Azimuth and elevation per satellite
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgSvAzEl = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_SV_AZ_EL";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgSvAzEl.prototype = Object.create(SBP.prototype);
MsgSvAzEl.prototype.messageType = "MSG_SV_AZ_EL";
MsgSvAzEl.prototype.msg_type = 0x0097;
MsgSvAzEl.prototype.constructor = MsgSvAzEl;
MsgSvAzEl.prototype.parser = new Parser()
  .endianess('little')
  .array('azel', { type: SvAzEl.prototype.parser, readUntil: 'eof' });
MsgSvAzEl.prototype.fieldSpec = [];
MsgSvAzEl.prototype.fieldSpec.push(['azel', 'array', SvAzEl.prototype.fieldSpec, function () { return this.fields.array.length; }, null]);

/**
 * SBP class for message MSG_OSR (0x0640).
 *
 * The OSR message contains network corrections in an observation-like format.
 *
 * Fields in the SBP payload (`sbp.payload`):
 * @field header ObservationHeader Header of a GPS observation message
 * @field obs array Network correction for a satellite signal.
 *
 * @param sbp An SBP object with a payload to be decoded.
 */
let MsgOsr = function (sbp, fields) {
  SBP.call(this, sbp);
  this.messageType = "MSG_OSR";
  this.fields = (fields || this.parser.parse(sbp.payload));

  return this;
};
MsgOsr.prototype = Object.create(SBP.prototype);
MsgOsr.prototype.messageType = "MSG_OSR";
MsgOsr.prototype.msg_type = 0x0640;
MsgOsr.prototype.constructor = MsgOsr;
MsgOsr.prototype.parser = new Parser()
  .endianess('little')
  .nest('header', { type: ObservationHeader.prototype.parser })
  .array('obs', { type: PackedOsrContent.prototype.parser, readUntil: 'eof' });
MsgOsr.prototype.fieldSpec = [];
MsgOsr.prototype.fieldSpec.push(['header', ObservationHeader.prototype.fieldSpec]);
MsgOsr.prototype.fieldSpec.push(['obs', 'array', PackedOsrContent.prototype.fieldSpec, function () { return this.fields.array.length; }, null]);

module.exports = {
  ObservationHeader: ObservationHeader,
  Doppler: Doppler,
  PackedObsContent: PackedObsContent,
  PackedOsrContent: PackedOsrContent,
  0x004A: MsgObs,
  MsgObs: MsgObs,
  0x0044: MsgBasePosLlh,
  MsgBasePosLlh: MsgBasePosLlh,
  0x0048: MsgBasePosEcef,
  MsgBasePosEcef: MsgBasePosEcef,
  EphemerisCommonContent: EphemerisCommonContent,
  EphemerisCommonContentDepB: EphemerisCommonContentDepB,
  EphemerisCommonContentDepA: EphemerisCommonContentDepA,
  0x0081: MsgEphemerisGpsDepE,
  MsgEphemerisGpsDepE: MsgEphemerisGpsDepE,
  0x0086: MsgEphemerisGpsDepF,
  MsgEphemerisGpsDepF: MsgEphemerisGpsDepF,
  0x008A: MsgEphemerisGps,
  MsgEphemerisGps: MsgEphemerisGps,
  0x008E: MsgEphemerisQzss,
  MsgEphemerisQzss: MsgEphemerisQzss,
  0x0089: MsgEphemerisBds,
  MsgEphemerisBds: MsgEphemerisBds,
  0x0095: MsgEphemerisGalDepA,
  MsgEphemerisGalDepA: MsgEphemerisGalDepA,
  0x008D: MsgEphemerisGal,
  MsgEphemerisGal: MsgEphemerisGal,
  0x0082: MsgEphemerisSbasDepA,
  MsgEphemerisSbasDepA: MsgEphemerisSbasDepA,
  0x0083: MsgEphemerisGloDepA,
  MsgEphemerisGloDepA: MsgEphemerisGloDepA,
  0x0084: MsgEphemerisSbasDepB,
  MsgEphemerisSbasDepB: MsgEphemerisSbasDepB,
  0x008C: MsgEphemerisSbas,
  MsgEphemerisSbas: MsgEphemerisSbas,
  0x0085: MsgEphemerisGloDepB,
  MsgEphemerisGloDepB: MsgEphemerisGloDepB,
  0x0087: MsgEphemerisGloDepC,
  MsgEphemerisGloDepC: MsgEphemerisGloDepC,
  0x0088: MsgEphemerisGloDepD,
  MsgEphemerisGloDepD: MsgEphemerisGloDepD,
  0x008B: MsgEphemerisGlo,
  MsgEphemerisGlo: MsgEphemerisGlo,
  0x0080: MsgEphemerisDepD,
  MsgEphemerisDepD: MsgEphemerisDepD,
  0x001A: MsgEphemerisDepA,
  MsgEphemerisDepA: MsgEphemerisDepA,
  0x0046: MsgEphemerisDepB,
  MsgEphemerisDepB: MsgEphemerisDepB,
  0x0047: MsgEphemerisDepC,
  MsgEphemerisDepC: MsgEphemerisDepC,
  ObservationHeaderDep: ObservationHeaderDep,
  CarrierPhaseDepA: CarrierPhaseDepA,
  PackedObsContentDepA: PackedObsContentDepA,
  PackedObsContentDepB: PackedObsContentDepB,
  PackedObsContentDepC: PackedObsContentDepC,
  0x0045: MsgObsDepA,
  MsgObsDepA: MsgObsDepA,
  0x0043: MsgObsDepB,
  MsgObsDepB: MsgObsDepB,
  0x0049: MsgObsDepC,
  MsgObsDepC: MsgObsDepC,
  0x0090: MsgIono,
  MsgIono: MsgIono,
  0x0091: MsgSvConfigurationGpsDep,
  MsgSvConfigurationGpsDep: MsgSvConfigurationGpsDep,
  GnssCapb: GnssCapb,
  0x0096: MsgGnssCapb,
  MsgGnssCapb: MsgGnssCapb,
  0x0092: MsgGroupDelayDepA,
  MsgGroupDelayDepA: MsgGroupDelayDepA,
  0x0093: MsgGroupDelayDepB,
  MsgGroupDelayDepB: MsgGroupDelayDepB,
  0x0094: MsgGroupDelay,
  MsgGroupDelay: MsgGroupDelay,
  0x0098: MsgGpsCnavMt30,
  MsgGpsCnavMt30: MsgGpsCnavMt30,
  0x009A: MsgBdsBcnav2Mt30,
  MsgBdsBcnav2Mt30: MsgBdsBcnav2Mt30,
  AlmanacCommonContent: AlmanacCommonContent,
  AlmanacCommonContentDep: AlmanacCommonContentDep,
  0x0070: MsgAlmanacGpsDep,
  MsgAlmanacGpsDep: MsgAlmanacGpsDep,
  0x0072: MsgAlmanacGps,
  MsgAlmanacGps: MsgAlmanacGps,
  0x0071: MsgAlmanacGloDep,
  MsgAlmanacGloDep: MsgAlmanacGloDep,
  0x0073: MsgAlmanacGlo,
  MsgAlmanacGlo: MsgAlmanacGlo,
  0x0075: MsgGloBiases,
  MsgGloBiases: MsgGloBiases,
  SvAzEl: SvAzEl,
  0x0097: MsgSvAzEl,
  MsgSvAzEl: MsgSvAzEl,
  0x0640: MsgOsr,
  MsgOsr: MsgOsr,
}
