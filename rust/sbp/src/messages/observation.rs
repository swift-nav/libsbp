// Copyright (C) 2015-2021 Swift Navigation Inc.
// Contact: https://support.swiftnav.com
//
// This source is subject to the license found in the file 'LICENSE' which must
// be distributed together with this source. All other rights reserved.
//
// THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
// EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
// WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.

//****************************************************************************
// Automatically generated from yaml/swiftnav/sbp/observation.yaml
// with generate.py. Please do not hand edit!
//****************************************************************************/
//! Satellite observation messages from the device. The SBP sender ID of 0
//! indicates remote observations from a GNSS base station, correction
//! network, or Skylark, Swift's cloud GNSS correction product.
pub use almanac_common_content::AlmanacCommonContent;
pub use almanac_common_content_dep::AlmanacCommonContentDep;
pub use carrier_phase_dep_a::CarrierPhaseDepA;
pub use doppler::Doppler;
pub use ephemeris_common_content::EphemerisCommonContent;
pub use ephemeris_common_content_dep_a::EphemerisCommonContentDepA;
pub use ephemeris_common_content_dep_b::EphemerisCommonContentDepB;
pub use gnss_capb::GnssCapb;
pub use msg_almanac_glo::MsgAlmanacGlo;
pub use msg_almanac_glo_dep::MsgAlmanacGloDep;
pub use msg_almanac_gps::MsgAlmanacGps;
pub use msg_almanac_gps_dep::MsgAlmanacGpsDep;
pub use msg_base_pos_ecef::MsgBasePosEcef;
pub use msg_base_pos_llh::MsgBasePosLlh;
pub use msg_bds_bcnav2_mt30::MsgBdsBcnav2Mt30;
pub use msg_ephemeris_bds::MsgEphemerisBds;
pub use msg_ephemeris_dep_a::MsgEphemerisDepA;
pub use msg_ephemeris_dep_b::MsgEphemerisDepB;
pub use msg_ephemeris_dep_c::MsgEphemerisDepC;
pub use msg_ephemeris_dep_d::MsgEphemerisDepD;
pub use msg_ephemeris_gal::MsgEphemerisGal;
pub use msg_ephemeris_gal_dep_a::MsgEphemerisGalDepA;
pub use msg_ephemeris_glo::MsgEphemerisGlo;
pub use msg_ephemeris_glo_dep_a::MsgEphemerisGloDepA;
pub use msg_ephemeris_glo_dep_b::MsgEphemerisGloDepB;
pub use msg_ephemeris_glo_dep_c::MsgEphemerisGloDepC;
pub use msg_ephemeris_glo_dep_d::MsgEphemerisGloDepD;
pub use msg_ephemeris_gps::MsgEphemerisGps;
pub use msg_ephemeris_gps_dep_e::MsgEphemerisGpsDepE;
pub use msg_ephemeris_gps_dep_f::MsgEphemerisGpsDepF;
pub use msg_ephemeris_qzss::MsgEphemerisQzss;
pub use msg_ephemeris_sbas::MsgEphemerisSbas;
pub use msg_ephemeris_sbas_dep_a::MsgEphemerisSbasDepA;
pub use msg_ephemeris_sbas_dep_b::MsgEphemerisSbasDepB;
pub use msg_glo_biases::MsgGloBiases;
pub use msg_gnss_capb::MsgGnssCapb;
pub use msg_gps_cnav_mt30::MsgGpsCnavMt30;
pub use msg_group_delay::MsgGroupDelay;
pub use msg_group_delay_dep_a::MsgGroupDelayDepA;
pub use msg_group_delay_dep_b::MsgGroupDelayDepB;
pub use msg_iono::MsgIono;
pub use msg_obs::MsgObs;
pub use msg_obs_dep_a::MsgObsDepA;
pub use msg_obs_dep_b::MsgObsDepB;
pub use msg_obs_dep_c::MsgObsDepC;
pub use msg_osr::MsgOsr;
pub use msg_sv_az_el::MsgSvAzEl;
pub use msg_sv_configuration_gps_dep::MsgSvConfigurationGpsDep;
pub use observation_header::ObservationHeader;
pub use observation_header_dep::ObservationHeaderDep;
pub use packed_obs_content::PackedObsContent;
pub use packed_obs_content_dep_a::PackedObsContentDepA;
pub use packed_obs_content_dep_b::PackedObsContentDepB;
pub use packed_obs_content_dep_c::PackedObsContentDepC;
pub use packed_osr_content::PackedOsrContent;
pub use sv_az_el::SvAzEl;

pub mod almanac_common_content {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;
    /// Common fields for every almanac message
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct AlmanacCommonContent {
        /// GNSS signal identifier
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignal,
        /// Reference time of almanac
        #[cfg_attr(feature = "serde", serde(rename = "toa"))]
        pub toa: GpsTimeSec,
        /// User Range Accuracy
        #[cfg_attr(feature = "serde", serde(rename = "ura"))]
        pub ura: f64,
        /// Curve fit interval
        #[cfg_attr(feature = "serde", serde(rename = "fit_interval"))]
        pub fit_interval: u32,
        /// Status of almanac, 1 = valid, 0 = invalid
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        /// Satellite health status for GPS:
        ///   - bits 5-7: NAV data health status. See IS-GPS-200H
        ///     Table 20-VII: NAV Data Health Indications.
        ///   - bits 0-4: Signal health status. See IS-GPS-200H
        ///     Table 20-VIII. Codes for Health of SV Signal
        ///     Components.
        ///
        /// Satellite health status for GLO (see GLO ICD 5.1 table 5.1 for details):
        ///   - bit 0: C(n), "unhealthy" flag that is transmitted within
        ///     non-immediate data and indicates overall constellation status
        ///     at the moment of almanac uploading.
        ///     '0' indicates malfunction of n-satellite.
        ///     '1' indicates that n-satellite is operational.
        ///   - bit 1: Bn(ln), '0' indicates the satellite is operational
        ///     and suitable for navigation.
        #[cfg_attr(feature = "serde", serde(rename = "health_bits"))]
        pub health_bits: u8,
    }

    impl WireFormat for AlmanacCommonContent {
        const MIN_LEN: usize = <GnssSignal as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u32 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.sid)
                + WireFormat::len(&self.toa)
                + WireFormat::len(&self.ura)
                + WireFormat::len(&self.fit_interval)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.health_bits)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.toa, buf);
            WireFormat::write(&self.ura, buf);
            WireFormat::write(&self.fit_interval, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.health_bits, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            AlmanacCommonContent {
                sid: WireFormat::parse_unchecked(buf),
                toa: WireFormat::parse_unchecked(buf),
                ura: WireFormat::parse_unchecked(buf),
                fit_interval: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                health_bits: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod almanac_common_content_dep {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;
    /// Common fields for every almanac message
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct AlmanacCommonContentDep {
        /// GNSS signal identifier
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignalDep,
        /// Reference time of almanac
        #[cfg_attr(feature = "serde", serde(rename = "toa"))]
        pub toa: GpsTimeSec,
        /// User Range Accuracy
        #[cfg_attr(feature = "serde", serde(rename = "ura"))]
        pub ura: f64,
        /// Curve fit interval
        #[cfg_attr(feature = "serde", serde(rename = "fit_interval"))]
        pub fit_interval: u32,
        /// Status of almanac, 1 = valid, 0 = invalid
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        /// Satellite health status for GPS:
        ///   - bits 5-7: NAV data health status. See IS-GPS-200H
        ///     Table 20-VII: NAV Data Health Indications.
        ///   - bits 0-4: Signal health status. See IS-GPS-200H
        ///     Table 20-VIII. Codes for Health of SV Signal
        ///     Components.
        ///
        /// Satellite health status for GLO (see GLO ICD 5.1 table 5.1 for details):
        ///   - bit 0: C(n), "unhealthy" flag that is transmitted within
        ///     non-immediate data and indicates overall constellation status
        ///     at the moment of almanac uploading.
        ///     '0' indicates malfunction of n-satellite.
        ///     '1' indicates that n-satellite is operational.
        ///   - bit 1: Bn(ln), '0' indicates the satellite is operational
        ///     and suitable for navigation.
        #[cfg_attr(feature = "serde", serde(rename = "health_bits"))]
        pub health_bits: u8,
    }

    impl WireFormat for AlmanacCommonContentDep {
        const MIN_LEN: usize = <GnssSignalDep as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u32 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.sid)
                + WireFormat::len(&self.toa)
                + WireFormat::len(&self.ura)
                + WireFormat::len(&self.fit_interval)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.health_bits)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.toa, buf);
            WireFormat::write(&self.ura, buf);
            WireFormat::write(&self.fit_interval, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.health_bits, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            AlmanacCommonContentDep {
                sid: WireFormat::parse_unchecked(buf),
                toa: WireFormat::parse_unchecked(buf),
                ura: WireFormat::parse_unchecked(buf),
                fit_interval: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                health_bits: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod carrier_phase_dep_a {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// GPS carrier phase measurement
    ///
    /// Carrier phase measurement in cycles represented as a 40-bit fixed point
    /// number with Q32.8 layout, i.e. 32-bits of whole cycles and 8-bits of
    /// fractional cycles. This has the opposite sign convention than a typical
    /// GPS receiver and the phase has the opposite sign as the pseudorange.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct CarrierPhaseDepA {
        /// Carrier phase whole cycles
        #[cfg_attr(feature = "serde", serde(rename = "i"))]
        pub i: i32,
        /// Carrier phase fractional part
        #[cfg_attr(feature = "serde", serde(rename = "f"))]
        pub f: u8,
    }

    impl WireFormat for CarrierPhaseDepA {
        const MIN_LEN: usize = <i32 as WireFormat>::MIN_LEN + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.i) + WireFormat::len(&self.f)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.i, buf);
            WireFormat::write(&self.f, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            CarrierPhaseDepA {
                i: WireFormat::parse_unchecked(buf),
                f: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod doppler {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// GNSS doppler measurement
    ///
    /// Doppler measurement in Hz represented as a 24-bit fixed point number with
    /// Q16.8 layout, i.e. 16-bits of whole doppler and 8-bits of fractional
    /// doppler. This doppler is defined as positive for approaching satellites.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct Doppler {
        /// Doppler whole Hz
        #[cfg_attr(feature = "serde", serde(rename = "i"))]
        pub i: i16,
        /// Doppler fractional part
        #[cfg_attr(feature = "serde", serde(rename = "f"))]
        pub f: u8,
    }

    impl WireFormat for Doppler {
        const MIN_LEN: usize = <i16 as WireFormat>::MIN_LEN + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.i) + WireFormat::len(&self.f)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.i, buf);
            WireFormat::write(&self.f, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            Doppler {
                i: WireFormat::parse_unchecked(buf),
                f: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod ephemeris_common_content {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;
    /// Common fields for every ephemeris message
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct EphemerisCommonContent {
        /// GNSS signal identifier (16 bit)
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignal,
        /// Time of Ephemerides
        #[cfg_attr(feature = "serde", serde(rename = "toe"))]
        pub toe: GpsTimeSec,
        /// User Range Accuracy
        #[cfg_attr(feature = "serde", serde(rename = "ura"))]
        pub ura: f32,
        /// Curve fit interval
        #[cfg_attr(feature = "serde", serde(rename = "fit_interval"))]
        pub fit_interval: u32,
        /// Status of ephemeris, 1 = valid, 0 = invalid
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        /// Satellite health status.
        /// GPS: ICD-GPS-200, chapter 20.3.3.3.1.4
        /// SBAS: 0 = valid, non-zero = invalid
        /// GLO: 0 = valid, non-zero = invalid
        #[cfg_attr(feature = "serde", serde(rename = "health_bits"))]
        pub health_bits: u8,
    }

    impl WireFormat for EphemerisCommonContent {
        const MIN_LEN: usize = <GnssSignal as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <u32 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.sid)
                + WireFormat::len(&self.toe)
                + WireFormat::len(&self.ura)
                + WireFormat::len(&self.fit_interval)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.health_bits)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.toe, buf);
            WireFormat::write(&self.ura, buf);
            WireFormat::write(&self.fit_interval, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.health_bits, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            EphemerisCommonContent {
                sid: WireFormat::parse_unchecked(buf),
                toe: WireFormat::parse_unchecked(buf),
                ura: WireFormat::parse_unchecked(buf),
                fit_interval: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                health_bits: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod ephemeris_common_content_dep_a {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;
    /// Common fields for every ephemeris message
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct EphemerisCommonContentDepA {
        /// GNSS signal identifier
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignalDep,
        /// Time of Ephemerides
        #[cfg_attr(feature = "serde", serde(rename = "toe"))]
        pub toe: GpsTimeDep,
        /// User Range Accuracy
        #[cfg_attr(feature = "serde", serde(rename = "ura"))]
        pub ura: f64,
        /// Curve fit interval
        #[cfg_attr(feature = "serde", serde(rename = "fit_interval"))]
        pub fit_interval: u32,
        /// Status of ephemeris, 1 = valid, 0 = invalid
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        /// Satellite health status.
        /// GPS: ICD-GPS-200, chapter 20.3.3.3.1.4
        /// SBAS: 0 = valid, non-zero = invalid
        /// GLO: 0 = valid, non-zero = invalid
        #[cfg_attr(feature = "serde", serde(rename = "health_bits"))]
        pub health_bits: u8,
    }

    impl WireFormat for EphemerisCommonContentDepA {
        const MIN_LEN: usize = <GnssSignalDep as WireFormat>::MIN_LEN
            + <GpsTimeDep as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u32 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.sid)
                + WireFormat::len(&self.toe)
                + WireFormat::len(&self.ura)
                + WireFormat::len(&self.fit_interval)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.health_bits)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.toe, buf);
            WireFormat::write(&self.ura, buf);
            WireFormat::write(&self.fit_interval, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.health_bits, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            EphemerisCommonContentDepA {
                sid: WireFormat::parse_unchecked(buf),
                toe: WireFormat::parse_unchecked(buf),
                ura: WireFormat::parse_unchecked(buf),
                fit_interval: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                health_bits: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod ephemeris_common_content_dep_b {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;
    /// Common fields for every ephemeris message
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct EphemerisCommonContentDepB {
        /// GNSS signal identifier (16 bit)
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignal,
        /// Time of Ephemerides
        #[cfg_attr(feature = "serde", serde(rename = "toe"))]
        pub toe: GpsTimeSec,
        /// User Range Accuracy
        #[cfg_attr(feature = "serde", serde(rename = "ura"))]
        pub ura: f64,
        /// Curve fit interval
        #[cfg_attr(feature = "serde", serde(rename = "fit_interval"))]
        pub fit_interval: u32,
        /// Status of ephemeris, 1 = valid, 0 = invalid
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        /// Satellite health status.
        /// GPS: ICD-GPS-200, chapter 20.3.3.3.1.4
        /// Others: 0 = valid, non-zero = invalid
        #[cfg_attr(feature = "serde", serde(rename = "health_bits"))]
        pub health_bits: u8,
    }

    impl WireFormat for EphemerisCommonContentDepB {
        const MIN_LEN: usize = <GnssSignal as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u32 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.sid)
                + WireFormat::len(&self.toe)
                + WireFormat::len(&self.ura)
                + WireFormat::len(&self.fit_interval)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.health_bits)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.toe, buf);
            WireFormat::write(&self.ura, buf);
            WireFormat::write(&self.fit_interval, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.health_bits, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            EphemerisCommonContentDepB {
                sid: WireFormat::parse_unchecked(buf),
                toe: WireFormat::parse_unchecked(buf),
                ura: WireFormat::parse_unchecked(buf),
                fit_interval: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                health_bits: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod gnss_capb {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;
    /// GNSS capabilities masks
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct GnssCapb {
        /// GPS SV active mask
        #[cfg_attr(feature = "serde", serde(rename = "gps_active"))]
        pub gps_active: u64,
        /// GPS L2C active mask
        #[cfg_attr(feature = "serde", serde(rename = "gps_l2c"))]
        pub gps_l2c: u64,
        /// GPS L5 active mask
        #[cfg_attr(feature = "serde", serde(rename = "gps_l5"))]
        pub gps_l5: u64,
        /// GLO active mask
        #[cfg_attr(feature = "serde", serde(rename = "glo_active"))]
        pub glo_active: u32,
        /// GLO L2OF active mask
        #[cfg_attr(feature = "serde", serde(rename = "glo_l2of"))]
        pub glo_l2of: u32,
        /// GLO L3 active mask
        #[cfg_attr(feature = "serde", serde(rename = "glo_l3"))]
        pub glo_l3: u32,
        /// SBAS active mask (PRNs 120..158, AN 7/62.2.2-18/18 Table B-23,
        /// <https://www.caat.or.th/wp-content/uploads/2018/03/SL-2018.18.E-1.pdf>)
        #[cfg_attr(feature = "serde", serde(rename = "sbas_active"))]
        pub sbas_active: u64,
        /// SBAS L5 active mask (PRNs 120..158, AN 7/62.2.2-18/18 Table B-23,
        /// <https://www.caat.or.th/wp-content/uploads/2018/03/SL-2018.18.E-1.pdf>)
        #[cfg_attr(feature = "serde", serde(rename = "sbas_l5"))]
        pub sbas_l5: u64,
        /// BDS active mask
        #[cfg_attr(feature = "serde", serde(rename = "bds_active"))]
        pub bds_active: u64,
        /// BDS D2NAV active mask
        #[cfg_attr(feature = "serde", serde(rename = "bds_d2nav"))]
        pub bds_d2nav: u64,
        /// BDS B2 active mask
        #[cfg_attr(feature = "serde", serde(rename = "bds_b2"))]
        pub bds_b2: u64,
        /// BDS B2A active mask
        #[cfg_attr(feature = "serde", serde(rename = "bds_b2a"))]
        pub bds_b2a: u64,
        /// QZSS active mask
        #[cfg_attr(feature = "serde", serde(rename = "qzss_active"))]
        pub qzss_active: u32,
        /// GAL active mask
        #[cfg_attr(feature = "serde", serde(rename = "gal_active"))]
        pub gal_active: u64,
        /// GAL E5 active mask
        #[cfg_attr(feature = "serde", serde(rename = "gal_e5"))]
        pub gal_e5: u64,
    }

    impl WireFormat for GnssCapb {
        const MIN_LEN: usize = <u64 as WireFormat>::MIN_LEN
            + <u64 as WireFormat>::MIN_LEN
            + <u64 as WireFormat>::MIN_LEN
            + <u32 as WireFormat>::MIN_LEN
            + <u32 as WireFormat>::MIN_LEN
            + <u32 as WireFormat>::MIN_LEN
            + <u64 as WireFormat>::MIN_LEN
            + <u64 as WireFormat>::MIN_LEN
            + <u64 as WireFormat>::MIN_LEN
            + <u64 as WireFormat>::MIN_LEN
            + <u64 as WireFormat>::MIN_LEN
            + <u64 as WireFormat>::MIN_LEN
            + <u32 as WireFormat>::MIN_LEN
            + <u64 as WireFormat>::MIN_LEN
            + <u64 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.gps_active)
                + WireFormat::len(&self.gps_l2c)
                + WireFormat::len(&self.gps_l5)
                + WireFormat::len(&self.glo_active)
                + WireFormat::len(&self.glo_l2of)
                + WireFormat::len(&self.glo_l3)
                + WireFormat::len(&self.sbas_active)
                + WireFormat::len(&self.sbas_l5)
                + WireFormat::len(&self.bds_active)
                + WireFormat::len(&self.bds_d2nav)
                + WireFormat::len(&self.bds_b2)
                + WireFormat::len(&self.bds_b2a)
                + WireFormat::len(&self.qzss_active)
                + WireFormat::len(&self.gal_active)
                + WireFormat::len(&self.gal_e5)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.gps_active, buf);
            WireFormat::write(&self.gps_l2c, buf);
            WireFormat::write(&self.gps_l5, buf);
            WireFormat::write(&self.glo_active, buf);
            WireFormat::write(&self.glo_l2of, buf);
            WireFormat::write(&self.glo_l3, buf);
            WireFormat::write(&self.sbas_active, buf);
            WireFormat::write(&self.sbas_l5, buf);
            WireFormat::write(&self.bds_active, buf);
            WireFormat::write(&self.bds_d2nav, buf);
            WireFormat::write(&self.bds_b2, buf);
            WireFormat::write(&self.bds_b2a, buf);
            WireFormat::write(&self.qzss_active, buf);
            WireFormat::write(&self.gal_active, buf);
            WireFormat::write(&self.gal_e5, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            GnssCapb {
                gps_active: WireFormat::parse_unchecked(buf),
                gps_l2c: WireFormat::parse_unchecked(buf),
                gps_l5: WireFormat::parse_unchecked(buf),
                glo_active: WireFormat::parse_unchecked(buf),
                glo_l2of: WireFormat::parse_unchecked(buf),
                glo_l3: WireFormat::parse_unchecked(buf),
                sbas_active: WireFormat::parse_unchecked(buf),
                sbas_l5: WireFormat::parse_unchecked(buf),
                bds_active: WireFormat::parse_unchecked(buf),
                bds_d2nav: WireFormat::parse_unchecked(buf),
                bds_b2: WireFormat::parse_unchecked(buf),
                bds_b2a: WireFormat::parse_unchecked(buf),
                qzss_active: WireFormat::parse_unchecked(buf),
                gal_active: WireFormat::parse_unchecked(buf),
                gal_e5: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_almanac_glo {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Satellite broadcast almanac for GLO
    ///
    /// The almanac message returns a set of satellite orbit parameters. Almanac
    /// data is not very precise and is considered valid for up to several months.
    /// Please see the GLO ICD 5.1 "Chapter 4.5 Non-immediate information and
    /// almanac" for details.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgAlmanacGlo {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all almanac types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: AlmanacCommonContent,
        /// Longitude of the first ascending node of the orbit in PZ-90.02
        /// coordinate system
        #[cfg_attr(feature = "serde", serde(rename = "lambda_na"))]
        pub lambda_na: f64,
        /// Time of the first ascending node passage
        #[cfg_attr(feature = "serde", serde(rename = "t_lambda_na"))]
        pub t_lambda_na: f64,
        /// Value of inclination at instant of t_lambda
        #[cfg_attr(feature = "serde", serde(rename = "i"))]
        pub i: f64,
        /// Value of Draconian period at instant of t_lambda
        #[cfg_attr(feature = "serde", serde(rename = "t"))]
        pub t: f64,
        /// Rate of change of the Draconian period
        #[cfg_attr(feature = "serde", serde(rename = "t_dot"))]
        pub t_dot: f64,
        /// Eccentricity at instant of t_lambda
        #[cfg_attr(feature = "serde", serde(rename = "epsilon"))]
        pub epsilon: f64,
        /// Argument of perigee at instant of t_lambda
        #[cfg_attr(feature = "serde", serde(rename = "omega"))]
        pub omega: f64,
    }

    impl ConcreteMessage for MsgAlmanacGlo {
        const MESSAGE_TYPE: u16 = 115;
        const MESSAGE_NAME: &'static str = "MSG_ALMANAC_GLO";
    }

    impl SbpMessage for MsgAlmanacGlo {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgAlmanacGlo {
        fn friendly_name() -> &'static str {
            "ALMANAC GLO"
        }
    }

    impl TryFrom<Sbp> for MsgAlmanacGlo {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgAlmanacGlo(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgAlmanacGlo {
        const MIN_LEN: usize = <AlmanacCommonContent as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.lambda_na)
                + WireFormat::len(&self.t_lambda_na)
                + WireFormat::len(&self.i)
                + WireFormat::len(&self.t)
                + WireFormat::len(&self.t_dot)
                + WireFormat::len(&self.epsilon)
                + WireFormat::len(&self.omega)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.lambda_na, buf);
            WireFormat::write(&self.t_lambda_na, buf);
            WireFormat::write(&self.i, buf);
            WireFormat::write(&self.t, buf);
            WireFormat::write(&self.t_dot, buf);
            WireFormat::write(&self.epsilon, buf);
            WireFormat::write(&self.omega, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgAlmanacGlo {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                lambda_na: WireFormat::parse_unchecked(buf),
                t_lambda_na: WireFormat::parse_unchecked(buf),
                i: WireFormat::parse_unchecked(buf),
                t: WireFormat::parse_unchecked(buf),
                t_dot: WireFormat::parse_unchecked(buf),
                epsilon: WireFormat::parse_unchecked(buf),
                omega: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_almanac_glo_dep {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgAlmanacGloDep {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all almanac types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: AlmanacCommonContentDep,
        /// Longitude of the first ascending node of the orbit in PZ-90.02
        /// coordinate system
        #[cfg_attr(feature = "serde", serde(rename = "lambda_na"))]
        pub lambda_na: f64,
        /// Time of the first ascending node passage
        #[cfg_attr(feature = "serde", serde(rename = "t_lambda_na"))]
        pub t_lambda_na: f64,
        /// Value of inclination at instant of t_lambda
        #[cfg_attr(feature = "serde", serde(rename = "i"))]
        pub i: f64,
        /// Value of Draconian period at instant of t_lambda
        #[cfg_attr(feature = "serde", serde(rename = "t"))]
        pub t: f64,
        /// Rate of change of the Draconian period
        #[cfg_attr(feature = "serde", serde(rename = "t_dot"))]
        pub t_dot: f64,
        /// Eccentricity at instant of t_lambda
        #[cfg_attr(feature = "serde", serde(rename = "epsilon"))]
        pub epsilon: f64,
        /// Argument of perigee at instant of t_lambda
        #[cfg_attr(feature = "serde", serde(rename = "omega"))]
        pub omega: f64,
    }

    impl ConcreteMessage for MsgAlmanacGloDep {
        const MESSAGE_TYPE: u16 = 113;
        const MESSAGE_NAME: &'static str = "MSG_ALMANAC_GLO_DEP";
    }

    impl SbpMessage for MsgAlmanacGloDep {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgAlmanacGloDep {
        fn friendly_name() -> &'static str {
            "ALMANAC GLO DEP"
        }
    }

    impl TryFrom<Sbp> for MsgAlmanacGloDep {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgAlmanacGloDep(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgAlmanacGloDep {
        const MIN_LEN: usize = <AlmanacCommonContentDep as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.lambda_na)
                + WireFormat::len(&self.t_lambda_na)
                + WireFormat::len(&self.i)
                + WireFormat::len(&self.t)
                + WireFormat::len(&self.t_dot)
                + WireFormat::len(&self.epsilon)
                + WireFormat::len(&self.omega)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.lambda_na, buf);
            WireFormat::write(&self.t_lambda_na, buf);
            WireFormat::write(&self.i, buf);
            WireFormat::write(&self.t, buf);
            WireFormat::write(&self.t_dot, buf);
            WireFormat::write(&self.epsilon, buf);
            WireFormat::write(&self.omega, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgAlmanacGloDep {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                lambda_na: WireFormat::parse_unchecked(buf),
                t_lambda_na: WireFormat::parse_unchecked(buf),
                i: WireFormat::parse_unchecked(buf),
                t: WireFormat::parse_unchecked(buf),
                t_dot: WireFormat::parse_unchecked(buf),
                epsilon: WireFormat::parse_unchecked(buf),
                omega: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_almanac_gps {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Satellite broadcast almanac for GPS
    ///
    /// The almanac message returns a set of satellite orbit parameters. Almanac
    /// data is not very precise and is considered valid for up to several months.
    /// Please see the Navstar GPS Space Segment/Navigation user interfaces (ICD-
    /// GPS-200, Chapter 20.3.3.5.1.2 Almanac Data) for more details.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgAlmanacGps {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all almanac types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: AlmanacCommonContent,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f64,
    }

    impl ConcreteMessage for MsgAlmanacGps {
        const MESSAGE_TYPE: u16 = 114;
        const MESSAGE_NAME: &'static str = "MSG_ALMANAC_GPS";
    }

    impl SbpMessage for MsgAlmanacGps {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgAlmanacGps {
        fn friendly_name() -> &'static str {
            "ALMANAC GPS"
        }
    }

    impl TryFrom<Sbp> for MsgAlmanacGps {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgAlmanacGps(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgAlmanacGps {
        const MIN_LEN: usize = <AlmanacCommonContent as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgAlmanacGps {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_almanac_gps_dep {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgAlmanacGpsDep {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all almanac types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: AlmanacCommonContentDep,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f64,
    }

    impl ConcreteMessage for MsgAlmanacGpsDep {
        const MESSAGE_TYPE: u16 = 112;
        const MESSAGE_NAME: &'static str = "MSG_ALMANAC_GPS_DEP";
    }

    impl SbpMessage for MsgAlmanacGpsDep {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgAlmanacGpsDep {
        fn friendly_name() -> &'static str {
            "ALMANAC GPS DEP"
        }
    }

    impl TryFrom<Sbp> for MsgAlmanacGpsDep {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgAlmanacGpsDep(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgAlmanacGpsDep {
        const MIN_LEN: usize = <AlmanacCommonContentDep as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgAlmanacGpsDep {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_base_pos_ecef {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Base station position in ECEF
    ///
    /// The base station position message is the position reported by the base
    /// station itself in absolute Earth Centered Earth Fixed coordinates. It is
    /// used for pseudo-absolute RTK positioning, and is required to be a high-
    /// accuracy surveyed location of the base station. Any error here will result
    /// in an error in the pseudo-absolute position output.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgBasePosEcef {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// ECEF X coordinate
        #[cfg_attr(feature = "serde", serde(rename = "x"))]
        pub x: f64,
        /// ECEF Y coordinate
        #[cfg_attr(feature = "serde", serde(rename = "y"))]
        pub y: f64,
        /// ECEF Z coordinate
        #[cfg_attr(feature = "serde", serde(rename = "z"))]
        pub z: f64,
    }

    impl ConcreteMessage for MsgBasePosEcef {
        const MESSAGE_TYPE: u16 = 72;
        const MESSAGE_NAME: &'static str = "MSG_BASE_POS_ECEF";
    }

    impl SbpMessage for MsgBasePosEcef {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgBasePosEcef {
        fn friendly_name() -> &'static str {
            "BASE POS ECEF"
        }
    }

    impl TryFrom<Sbp> for MsgBasePosEcef {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgBasePosEcef(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgBasePosEcef {
        const MIN_LEN: usize = <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.x) + WireFormat::len(&self.y) + WireFormat::len(&self.z)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.x, buf);
            WireFormat::write(&self.y, buf);
            WireFormat::write(&self.z, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgBasePosEcef {
                sender_id: None,
                x: WireFormat::parse_unchecked(buf),
                y: WireFormat::parse_unchecked(buf),
                z: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_base_pos_llh {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Base station position
    ///
    /// The base station position message is the position reported by the base
    /// station itself. It is used for pseudo-absolute RTK positioning, and is
    /// required to be a high-accuracy surveyed location of the base station. Any
    /// error here will result in an error in the pseudo-absolute position output.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgBasePosLlh {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Latitude
        #[cfg_attr(feature = "serde", serde(rename = "lat"))]
        pub lat: f64,
        /// Longitude
        #[cfg_attr(feature = "serde", serde(rename = "lon"))]
        pub lon: f64,
        /// Height
        #[cfg_attr(feature = "serde", serde(rename = "height"))]
        pub height: f64,
    }

    impl ConcreteMessage for MsgBasePosLlh {
        const MESSAGE_TYPE: u16 = 68;
        const MESSAGE_NAME: &'static str = "MSG_BASE_POS_LLH";
    }

    impl SbpMessage for MsgBasePosLlh {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgBasePosLlh {
        fn friendly_name() -> &'static str {
            "BASE POS LLH"
        }
    }

    impl TryFrom<Sbp> for MsgBasePosLlh {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgBasePosLlh(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgBasePosLlh {
        const MIN_LEN: usize = <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.lat) + WireFormat::len(&self.lon) + WireFormat::len(&self.height)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.lat, buf);
            WireFormat::write(&self.lon, buf);
            WireFormat::write(&self.height, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgBasePosLlh {
                sender_id: None,
                lat: WireFormat::parse_unchecked(buf),
                lon: WireFormat::parse_unchecked(buf),
                height: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_bds_bcnav2_mt30 {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// BDS B-CNAV2 message type 30 (clock, group delay and ionosphere)
    ///
    /// The decoded content of one BeiDou B-CNAV2 message of type 30, broadcast on
    /// the B2a data component (BDS-SIS-ICD-B2a-1.0 Figure 6-5). A decoder sends
    /// one message for each type 30 message that it receives, with no data from
    /// other message types. Each value is the broadcast value multiplied by the
    /// scale factor of the ICD, with no loss of resolution: each float field
    /// holds a broadcast value of at most 24 significant bits, which a float
    /// keeps exactly. All times are GPS time (BDT plus 14 s, with GPS week
    /// numbers), as in MSG_EPHEMERIS_BDS. The clock correction uses the algorithm
    /// of section 7.5.2 with the parameters of Table 7-5. The clock correction
    /// includes the group delay of the B3I signal. The group delay parameters
    /// (section 7.6, Table 7-6) give the B1C and B2a signals relative to B3I,
    /// with the sign as broadcast: a single-frequency user corrects the satellite
    /// code phase offset t_SV by subtracting TGD_B2ap on the B2a pilot component,
    /// and by subtracting TGD_B2ap and ISC_B2ad on the B2a data component
    /// (equations 7-4 and 7-5). A single-frequency user of the B1C pilot
    /// component subtracts TGD_B1Cp (BDS-SIS-ICD-B1C-1.0 section 7.6.2). This
    /// sign convention is not the same as for GPS. ISC_B1Cd is not in this
    /// message: only B-CNAV1 carries it. The ionospheric parameters are those of
    /// the BeiDou Global Ionospheric delay correction Model (BDGIM), section 7.8
    /// (Table 7-10).
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgBdsBcnav2Mt30 {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Satellite PRN and the signal that carried the message, for example the
        /// B2a data component
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignal,
        /// Transmission time of the start of this message, in GPS time. The message
        /// SOW times 3 s gives the start of this message in BDT (section 7.3), thus
        /// t_msg is SOW times 3 s plus 14 s. Message type 30 has no week number,
        /// thus the week comes from the time of reception; a result after the end
        /// of the week is in the next week.
        #[cfg_attr(feature = "serde", serde(rename = "t_msg"))]
        pub t_msg: GpsTimeSec,
        /// Satellite health status (section 7.14, Table 7-22)
        #[cfg_attr(feature = "serde", serde(rename = "health"))]
        pub health: u8,
        /// Satellite integrity status flags of the B2a and B1C signals (section
        /// 7.15, Table 7-23)
        #[cfg_attr(feature = "serde", serde(rename = "integrity"))]
        pub integrity: u8,
        /// Signal in space monitoring accuracy index SISMAI, 0 to 15 (section 7.17)
        #[cfg_attr(feature = "serde", serde(rename = "sismai"))]
        pub sismai: u8,
        /// Clock correction parameters reference time (section 7.5.1), in GPS time.
        /// The week puts toc within half a week of t_msg.
        #[cfg_attr(feature = "serde", serde(rename = "toc"))]
        pub toc: GpsTimeSec,
        /// Satellite clock time bias correction coefficient
        #[cfg_attr(feature = "serde", serde(rename = "a0"))]
        pub a0: f32,
        /// Satellite clock time drift correction coefficient
        #[cfg_attr(feature = "serde", serde(rename = "a1"))]
        pub a1: f32,
        /// Satellite clock time drift rate correction coefficient
        #[cfg_attr(feature = "serde", serde(rename = "a2"))]
        pub a2: f32,
        /// Issue of data, clock, 0 to 1023 (section 7.4.2)
        #[cfg_attr(feature = "serde", serde(rename = "iodc"))]
        pub iodc: u16,
        /// Group delay differential between the B2a pilot component and B3I
        #[cfg_attr(feature = "serde", serde(rename = "tgd_b2ap"))]
        pub tgd_b2ap: f32,
        /// Group delay differential between the B2a data and pilot components
        #[cfg_attr(feature = "serde", serde(rename = "isc_b2ad"))]
        pub isc_b2ad: f32,
        /// Group delay differential between the B1C pilot component and B3I
        #[cfg_attr(feature = "serde", serde(rename = "tgd_b1cp"))]
        pub tgd_b1cp: f32,
        /// Validity of the group delay fields. A bit is 1 when the decoder decoded
        /// the field and the value is usable. BDS-SIS-ICD-B2a-1.0 defines no
        /// broadcast value that marks a group delay as not available, and a
        /// broadcast 0 is a valid value. When a bit is 0, the field is 0.
        #[cfg_attr(feature = "serde", serde(rename = "gd_valid"))]
        pub gd_valid: u8,
        /// BDGIM parameter alpha_1
        #[cfg_attr(feature = "serde", serde(rename = "alpha1"))]
        pub alpha1: f32,
        /// BDGIM parameter alpha_2
        #[cfg_attr(feature = "serde", serde(rename = "alpha2"))]
        pub alpha2: f32,
        /// BDGIM parameter alpha_3
        #[cfg_attr(feature = "serde", serde(rename = "alpha3"))]
        pub alpha3: f32,
        /// BDGIM parameter alpha_4
        #[cfg_attr(feature = "serde", serde(rename = "alpha4"))]
        pub alpha4: f32,
        /// BDGIM parameter alpha_5. The scale factor of the ICD for this parameter
        /// is negative (-2^-3).
        #[cfg_attr(feature = "serde", serde(rename = "alpha5"))]
        pub alpha5: f32,
        /// BDGIM parameter alpha_6
        #[cfg_attr(feature = "serde", serde(rename = "alpha6"))]
        pub alpha6: f32,
        /// BDGIM parameter alpha_7
        #[cfg_attr(feature = "serde", serde(rename = "alpha7"))]
        pub alpha7: f32,
        /// BDGIM parameter alpha_8
        #[cfg_attr(feature = "serde", serde(rename = "alpha8"))]
        pub alpha8: f32,
        /// BDGIM parameter alpha_9
        #[cfg_attr(feature = "serde", serde(rename = "alpha9"))]
        pub alpha9: f32,
    }

    impl MsgBdsBcnav2Mt30 {
        /// Gets the [Hs][self::Hs] stored in the `health` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `Hs` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `Hs` were added.
        pub fn hs(&self) -> Result<Hs, u8> {
            get_bit_range!(self.health, u8, u8, 1, 0).try_into()
        }

        /// Set the bitrange corresponding to the [Hs][Hs] of the `health` bitfield.
        pub fn set_hs(&mut self, hs: Hs) {
            set_bit_range!(&mut self.health, hs, u8, u8, 1, 0);
        }

        /// Gets the [AifB1C][self::AifB1C] stored in the `integrity` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `AifB1C` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `AifB1C` were added.
        pub fn aif_b1_c(&self) -> Result<AifB1C, u8> {
            get_bit_range!(self.integrity, u8, u8, 5, 5).try_into()
        }

        /// Set the bitrange corresponding to the [AifB1C][AifB1C] of the `integrity` bitfield.
        pub fn set_aif_b1_c(&mut self, aif_b1_c: AifB1C) {
            set_bit_range!(&mut self.integrity, aif_b1_c, u8, u8, 5, 5);
        }

        /// Gets the [SifB1C][self::SifB1C] stored in the `integrity` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `SifB1C` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `SifB1C` were added.
        pub fn sif_b1_c(&self) -> Result<SifB1C, u8> {
            get_bit_range!(self.integrity, u8, u8, 4, 4).try_into()
        }

        /// Set the bitrange corresponding to the [SifB1C][SifB1C] of the `integrity` bitfield.
        pub fn set_sif_b1_c(&mut self, sif_b1_c: SifB1C) {
            set_bit_range!(&mut self.integrity, sif_b1_c, u8, u8, 4, 4);
        }

        /// Gets the [DifB1C][self::DifB1C] stored in the `integrity` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `DifB1C` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `DifB1C` were added.
        pub fn dif_b1_c(&self) -> Result<DifB1C, u8> {
            get_bit_range!(self.integrity, u8, u8, 3, 3).try_into()
        }

        /// Set the bitrange corresponding to the [DifB1C][DifB1C] of the `integrity` bitfield.
        pub fn set_dif_b1_c(&mut self, dif_b1_c: DifB1C) {
            set_bit_range!(&mut self.integrity, dif_b1_c, u8, u8, 3, 3);
        }

        /// Gets the [AifB2A][self::AifB2A] stored in the `integrity` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `AifB2A` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `AifB2A` were added.
        pub fn aif_b2a(&self) -> Result<AifB2A, u8> {
            get_bit_range!(self.integrity, u8, u8, 2, 2).try_into()
        }

        /// Set the bitrange corresponding to the [AifB2A][AifB2A] of the `integrity` bitfield.
        pub fn set_aif_b2a(&mut self, aif_b2a: AifB2A) {
            set_bit_range!(&mut self.integrity, aif_b2a, u8, u8, 2, 2);
        }

        /// Gets the [SifB2A][self::SifB2A] stored in the `integrity` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `SifB2A` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `SifB2A` were added.
        pub fn sif_b2a(&self) -> Result<SifB2A, u8> {
            get_bit_range!(self.integrity, u8, u8, 1, 1).try_into()
        }

        /// Set the bitrange corresponding to the [SifB2A][SifB2A] of the `integrity` bitfield.
        pub fn set_sif_b2a(&mut self, sif_b2a: SifB2A) {
            set_bit_range!(&mut self.integrity, sif_b2a, u8, u8, 1, 1);
        }

        /// Gets the [DifB2A][self::DifB2A] stored in the `integrity` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `DifB2A` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `DifB2A` were added.
        pub fn dif_b2a(&self) -> Result<DifB2A, u8> {
            get_bit_range!(self.integrity, u8, u8, 0, 0).try_into()
        }

        /// Set the bitrange corresponding to the [DifB2A][DifB2A] of the `integrity` bitfield.
        pub fn set_dif_b2a(&mut self, dif_b2a: DifB2A) {
            set_bit_range!(&mut self.integrity, dif_b2a, u8, u8, 0, 0);
        }

        /// Gets the [TgdB1CpValid][self::TgdB1CpValid] stored in the `gd_valid` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `TgdB1CpValid` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `TgdB1CpValid` were added.
        pub fn tgd_b1_cp_valid(&self) -> Result<TgdB1CpValid, u8> {
            get_bit_range!(self.gd_valid, u8, u8, 2, 2).try_into()
        }

        /// Set the bitrange corresponding to the [TgdB1CpValid][TgdB1CpValid] of the `gd_valid` bitfield.
        pub fn set_tgd_b1_cp_valid(&mut self, tgd_b1_cp_valid: TgdB1CpValid) {
            set_bit_range!(&mut self.gd_valid, tgd_b1_cp_valid, u8, u8, 2, 2);
        }

        /// Gets the [IscB2AdValid][self::IscB2AdValid] stored in the `gd_valid` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `IscB2AdValid` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `IscB2AdValid` were added.
        pub fn isc_b2ad_valid(&self) -> Result<IscB2AdValid, u8> {
            get_bit_range!(self.gd_valid, u8, u8, 1, 1).try_into()
        }

        /// Set the bitrange corresponding to the [IscB2AdValid][IscB2AdValid] of the `gd_valid` bitfield.
        pub fn set_isc_b2ad_valid(&mut self, isc_b2ad_valid: IscB2AdValid) {
            set_bit_range!(&mut self.gd_valid, isc_b2ad_valid, u8, u8, 1, 1);
        }

        /// Gets the [TgdB2ApValid][self::TgdB2ApValid] stored in the `gd_valid` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `TgdB2ApValid` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `TgdB2ApValid` were added.
        pub fn tgd_b2ap_valid(&self) -> Result<TgdB2ApValid, u8> {
            get_bit_range!(self.gd_valid, u8, u8, 0, 0).try_into()
        }

        /// Set the bitrange corresponding to the [TgdB2ApValid][TgdB2ApValid] of the `gd_valid` bitfield.
        pub fn set_tgd_b2ap_valid(&mut self, tgd_b2ap_valid: TgdB2ApValid) {
            set_bit_range!(&mut self.gd_valid, tgd_b2ap_valid, u8, u8, 0, 0);
        }
    }

    impl ConcreteMessage for MsgBdsBcnav2Mt30 {
        const MESSAGE_TYPE: u16 = 154;
        const MESSAGE_NAME: &'static str = "MSG_BDS_BCNAV2_MT30";
    }

    impl SbpMessage for MsgBdsBcnav2Mt30 {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgBdsBcnav2Mt30 {
        fn friendly_name() -> &'static str {
            "BDS BCNAV2 MT30"
        }
    }

    impl TryFrom<Sbp> for MsgBdsBcnav2Mt30 {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgBdsBcnav2Mt30(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgBdsBcnav2Mt30 {
        const MIN_LEN: usize = <GnssSignal as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.sid)
                + WireFormat::len(&self.t_msg)
                + WireFormat::len(&self.health)
                + WireFormat::len(&self.integrity)
                + WireFormat::len(&self.sismai)
                + WireFormat::len(&self.toc)
                + WireFormat::len(&self.a0)
                + WireFormat::len(&self.a1)
                + WireFormat::len(&self.a2)
                + WireFormat::len(&self.iodc)
                + WireFormat::len(&self.tgd_b2ap)
                + WireFormat::len(&self.isc_b2ad)
                + WireFormat::len(&self.tgd_b1cp)
                + WireFormat::len(&self.gd_valid)
                + WireFormat::len(&self.alpha1)
                + WireFormat::len(&self.alpha2)
                + WireFormat::len(&self.alpha3)
                + WireFormat::len(&self.alpha4)
                + WireFormat::len(&self.alpha5)
                + WireFormat::len(&self.alpha6)
                + WireFormat::len(&self.alpha7)
                + WireFormat::len(&self.alpha8)
                + WireFormat::len(&self.alpha9)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.t_msg, buf);
            WireFormat::write(&self.health, buf);
            WireFormat::write(&self.integrity, buf);
            WireFormat::write(&self.sismai, buf);
            WireFormat::write(&self.toc, buf);
            WireFormat::write(&self.a0, buf);
            WireFormat::write(&self.a1, buf);
            WireFormat::write(&self.a2, buf);
            WireFormat::write(&self.iodc, buf);
            WireFormat::write(&self.tgd_b2ap, buf);
            WireFormat::write(&self.isc_b2ad, buf);
            WireFormat::write(&self.tgd_b1cp, buf);
            WireFormat::write(&self.gd_valid, buf);
            WireFormat::write(&self.alpha1, buf);
            WireFormat::write(&self.alpha2, buf);
            WireFormat::write(&self.alpha3, buf);
            WireFormat::write(&self.alpha4, buf);
            WireFormat::write(&self.alpha5, buf);
            WireFormat::write(&self.alpha6, buf);
            WireFormat::write(&self.alpha7, buf);
            WireFormat::write(&self.alpha8, buf);
            WireFormat::write(&self.alpha9, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgBdsBcnav2Mt30 {
                sender_id: None,
                sid: WireFormat::parse_unchecked(buf),
                t_msg: WireFormat::parse_unchecked(buf),
                health: WireFormat::parse_unchecked(buf),
                integrity: WireFormat::parse_unchecked(buf),
                sismai: WireFormat::parse_unchecked(buf),
                toc: WireFormat::parse_unchecked(buf),
                a0: WireFormat::parse_unchecked(buf),
                a1: WireFormat::parse_unchecked(buf),
                a2: WireFormat::parse_unchecked(buf),
                iodc: WireFormat::parse_unchecked(buf),
                tgd_b2ap: WireFormat::parse_unchecked(buf),
                isc_b2ad: WireFormat::parse_unchecked(buf),
                tgd_b1cp: WireFormat::parse_unchecked(buf),
                gd_valid: WireFormat::parse_unchecked(buf),
                alpha1: WireFormat::parse_unchecked(buf),
                alpha2: WireFormat::parse_unchecked(buf),
                alpha3: WireFormat::parse_unchecked(buf),
                alpha4: WireFormat::parse_unchecked(buf),
                alpha5: WireFormat::parse_unchecked(buf),
                alpha6: WireFormat::parse_unchecked(buf),
                alpha7: WireFormat::parse_unchecked(buf),
                alpha8: WireFormat::parse_unchecked(buf),
                alpha9: WireFormat::parse_unchecked(buf),
            }
        }
    }

    /// HS
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Hs {
        /// Satellite healthy
        SatelliteHealthy = 0,

        /// Satellite unhealthy or in test
        SatelliteUnhealthyOrInTest = 1,
    }

    impl std::fmt::Display for Hs {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Hs::SatelliteHealthy => f.write_str("Satellite healthy"),
                Hs::SatelliteUnhealthyOrInTest => f.write_str("Satellite unhealthy or in test"),
            }
        }
    }

    impl TryFrom<u8> for Hs {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(Hs::SatelliteHealthy),
                1 => Ok(Hs::SatelliteUnhealthyOrInTest),
                i => Err(i),
            }
        }
    }

    /// AIF B1C
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum AifB1C {
        /// B1C SISMAI valid
        B1CSismaiValid = 0,

        /// B1C SISMAI not valid
        B1CSismaiNotValid = 1,
    }

    impl std::fmt::Display for AifB1C {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                AifB1C::B1CSismaiValid => f.write_str("B1C SISMAI valid"),
                AifB1C::B1CSismaiNotValid => f.write_str("B1C SISMAI not valid"),
            }
        }
    }

    impl TryFrom<u8> for AifB1C {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(AifB1C::B1CSismaiValid),
                1 => Ok(AifB1C::B1CSismaiNotValid),
                i => Err(i),
            }
        }
    }

    /// SIF B1C
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum SifB1C {
        /// B1C signal normal
        B1CSignalNormal = 0,

        /// B1C signal abnormal
        B1CSignalAbnormal = 1,
    }

    impl std::fmt::Display for SifB1C {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                SifB1C::B1CSignalNormal => f.write_str("B1C signal normal"),
                SifB1C::B1CSignalAbnormal => f.write_str("B1C signal abnormal"),
            }
        }
    }

    impl TryFrom<u8> for SifB1C {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(SifB1C::B1CSignalNormal),
                1 => Ok(SifB1C::B1CSignalAbnormal),
                i => Err(i),
            }
        }
    }

    /// DIF B1C
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum DifB1C {
        /// B1C message error within predicted accuracy
        B1CMessageErrorWithinPredictedAccuracy = 0,

        /// B1C message error exceeds predicted accuracy
        B1CMessageErrorExceedsPredictedAccuracy = 1,
    }

    impl std::fmt::Display for DifB1C {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                DifB1C::B1CMessageErrorWithinPredictedAccuracy => {
                    f.write_str("B1C message error within predicted accuracy")
                }
                DifB1C::B1CMessageErrorExceedsPredictedAccuracy => {
                    f.write_str("B1C message error exceeds predicted accuracy")
                }
            }
        }
    }

    impl TryFrom<u8> for DifB1C {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(DifB1C::B1CMessageErrorWithinPredictedAccuracy),
                1 => Ok(DifB1C::B1CMessageErrorExceedsPredictedAccuracy),
                i => Err(i),
            }
        }
    }

    /// AIF B2a
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum AifB2A {
        /// B2a SISMAI valid
        B2ASismaiValid = 0,

        /// B2a SISMAI not valid
        B2ASismaiNotValid = 1,
    }

    impl std::fmt::Display for AifB2A {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                AifB2A::B2ASismaiValid => f.write_str("B2a SISMAI valid"),
                AifB2A::B2ASismaiNotValid => f.write_str("B2a SISMAI not valid"),
            }
        }
    }

    impl TryFrom<u8> for AifB2A {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(AifB2A::B2ASismaiValid),
                1 => Ok(AifB2A::B2ASismaiNotValid),
                i => Err(i),
            }
        }
    }

    /// SIF B2a
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum SifB2A {
        /// B2a signal normal
        B2ASignalNormal = 0,

        /// B2a signal abnormal
        B2ASignalAbnormal = 1,
    }

    impl std::fmt::Display for SifB2A {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                SifB2A::B2ASignalNormal => f.write_str("B2a signal normal"),
                SifB2A::B2ASignalAbnormal => f.write_str("B2a signal abnormal"),
            }
        }
    }

    impl TryFrom<u8> for SifB2A {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(SifB2A::B2ASignalNormal),
                1 => Ok(SifB2A::B2ASignalAbnormal),
                i => Err(i),
            }
        }
    }

    /// DIF B2a
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum DifB2A {
        /// B2a message error within predicted accuracy
        B2AMessageErrorWithinPredictedAccuracy = 0,

        /// B2a message error exceeds predicted accuracy
        B2AMessageErrorExceedsPredictedAccuracy = 1,
    }

    impl std::fmt::Display for DifB2A {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                DifB2A::B2AMessageErrorWithinPredictedAccuracy => {
                    f.write_str("B2a message error within predicted accuracy")
                }
                DifB2A::B2AMessageErrorExceedsPredictedAccuracy => {
                    f.write_str("B2a message error exceeds predicted accuracy")
                }
            }
        }
    }

    impl TryFrom<u8> for DifB2A {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(DifB2A::B2AMessageErrorWithinPredictedAccuracy),
                1 => Ok(DifB2A::B2AMessageErrorExceedsPredictedAccuracy),
                i => Err(i),
            }
        }
    }

    /// TGD_B1Cp valid
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum TgdB1CpValid {
        /// TGD_B1Cp not valid
        TgdB1CpNotValid = 0,

        /// TGD_B1Cp valid
        TgdB1CpValid = 1,
    }

    impl std::fmt::Display for TgdB1CpValid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                TgdB1CpValid::TgdB1CpNotValid => f.write_str("TGD_B1Cp not valid"),
                TgdB1CpValid::TgdB1CpValid => f.write_str("TGD_B1Cp valid"),
            }
        }
    }

    impl TryFrom<u8> for TgdB1CpValid {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(TgdB1CpValid::TgdB1CpNotValid),
                1 => Ok(TgdB1CpValid::TgdB1CpValid),
                i => Err(i),
            }
        }
    }

    /// ISC_B2ad valid
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum IscB2AdValid {
        /// ISC_B2ad not valid
        IscB2AdNotValid = 0,

        /// ISC_B2ad valid
        IscB2AdValid = 1,
    }

    impl std::fmt::Display for IscB2AdValid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                IscB2AdValid::IscB2AdNotValid => f.write_str("ISC_B2ad not valid"),
                IscB2AdValid::IscB2AdValid => f.write_str("ISC_B2ad valid"),
            }
        }
    }

    impl TryFrom<u8> for IscB2AdValid {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(IscB2AdValid::IscB2AdNotValid),
                1 => Ok(IscB2AdValid::IscB2AdValid),
                i => Err(i),
            }
        }
    }

    /// TGD_B2ap valid
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum TgdB2ApValid {
        /// TGD_B2ap not valid
        TgdB2ApNotValid = 0,

        /// TGD_B2ap valid
        TgdB2ApValid = 1,
    }

    impl std::fmt::Display for TgdB2ApValid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                TgdB2ApValid::TgdB2ApNotValid => f.write_str("TGD_B2ap not valid"),
                TgdB2ApValid::TgdB2ApValid => f.write_str("TGD_B2ap valid"),
            }
        }
    }

    impl TryFrom<u8> for TgdB2ApValid {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(TgdB2ApValid::TgdB2ApNotValid),
                1 => Ok(TgdB2ApValid::TgdB2ApValid),
                i => Err(i),
            }
        }
    }
}

pub mod msg_ephemeris_bds {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Satellite broadcast ephemeris for BDS
    ///
    /// The ephemeris message returns a set of satellite orbit parameters that is
    /// used to calculate BDS satellite position, velocity, and clock offset.
    /// Please see the BeiDou Navigation Satellite System SIS-ICD Version 2.1,
    /// Table 5-9 for more details.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisBds {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContent,
        /// Group delay differential for B1
        #[cfg_attr(feature = "serde", serde(rename = "tgd1"))]
        pub tgd1: f32,
        /// Group delay differential for B2
        #[cfg_attr(feature = "serde", serde(rename = "tgd2"))]
        pub tgd2: f32,
        /// Amplitude of the sine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rs"))]
        pub c_rs: f32,
        /// Amplitude of the cosine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rc"))]
        pub c_rc: f32,
        /// Amplitude of the cosine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_uc"))]
        pub c_uc: f32,
        /// Amplitude of the sine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_us"))]
        pub c_us: f32,
        /// Amplitude of the cosine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_ic"))]
        pub c_ic: f32,
        /// Amplitude of the sine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_is"))]
        pub c_is: f32,
        /// Mean motion difference
        #[cfg_attr(feature = "serde", serde(rename = "dn"))]
        pub dn: f64,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Inclination first derivative
        #[cfg_attr(feature = "serde", serde(rename = "inc_dot"))]
        pub inc_dot: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f32,
        /// Polynomial clock correction coefficient (rate of clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f32,
        /// Clock reference
        #[cfg_attr(feature = "serde", serde(rename = "toc"))]
        pub toc: GpsTimeSec,
        /// Issue of ephemeris data
        /// Calculated from the navigation data parameter t_oe per RTCM/CSNO
        /// recommendation: IODE = mod (t_oe / 720, 240)
        #[cfg_attr(feature = "serde", serde(rename = "iode"))]
        pub iode: u8,
        /// Issue of clock data
        /// Calculated from the navigation data parameter t_oe per RTCM/CSNO
        /// recommendation: IODE = mod (t_oc / 720, 240)
        #[cfg_attr(feature = "serde", serde(rename = "iodc"))]
        pub iodc: u16,
    }

    impl ConcreteMessage for MsgEphemerisBds {
        const MESSAGE_TYPE: u16 = 137;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_BDS";
    }

    impl SbpMessage for MsgEphemerisBds {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisBds {
        fn friendly_name() -> &'static str {
            "EPH BDS"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisBds {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisBds(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisBds {
        const MIN_LEN: usize = <EphemerisCommonContent as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.tgd1)
                + WireFormat::len(&self.tgd2)
                + WireFormat::len(&self.c_rs)
                + WireFormat::len(&self.c_rc)
                + WireFormat::len(&self.c_uc)
                + WireFormat::len(&self.c_us)
                + WireFormat::len(&self.c_ic)
                + WireFormat::len(&self.c_is)
                + WireFormat::len(&self.dn)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.inc_dot)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.toc)
                + WireFormat::len(&self.iode)
                + WireFormat::len(&self.iodc)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.tgd1, buf);
            WireFormat::write(&self.tgd2, buf);
            WireFormat::write(&self.c_rs, buf);
            WireFormat::write(&self.c_rc, buf);
            WireFormat::write(&self.c_uc, buf);
            WireFormat::write(&self.c_us, buf);
            WireFormat::write(&self.c_ic, buf);
            WireFormat::write(&self.c_is, buf);
            WireFormat::write(&self.dn, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.inc_dot, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.toc, buf);
            WireFormat::write(&self.iode, buf);
            WireFormat::write(&self.iodc, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisBds {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                tgd1: WireFormat::parse_unchecked(buf),
                tgd2: WireFormat::parse_unchecked(buf),
                c_rs: WireFormat::parse_unchecked(buf),
                c_rc: WireFormat::parse_unchecked(buf),
                c_uc: WireFormat::parse_unchecked(buf),
                c_us: WireFormat::parse_unchecked(buf),
                c_ic: WireFormat::parse_unchecked(buf),
                c_is: WireFormat::parse_unchecked(buf),
                dn: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                inc_dot: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                toc: WireFormat::parse_unchecked(buf),
                iode: WireFormat::parse_unchecked(buf),
                iodc: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_dep_a {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisDepA {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Group delay differential between L1 and L2
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: f64,
        /// Amplitude of the sine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rs"))]
        pub c_rs: f64,
        /// Amplitude of the cosine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rc"))]
        pub c_rc: f64,
        /// Amplitude of the cosine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_uc"))]
        pub c_uc: f64,
        /// Amplitude of the sine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_us"))]
        pub c_us: f64,
        /// Amplitude of the cosine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_ic"))]
        pub c_ic: f64,
        /// Amplitude of the sine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_is"))]
        pub c_is: f64,
        /// Mean motion difference
        #[cfg_attr(feature = "serde", serde(rename = "dn"))]
        pub dn: f64,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Inclination first derivative
        #[cfg_attr(feature = "serde", serde(rename = "inc_dot"))]
        pub inc_dot: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f64,
        /// Polynomial clock correction coefficient (rate of clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f64,
        /// Time of week
        #[cfg_attr(feature = "serde", serde(rename = "toe_tow"))]
        pub toe_tow: f64,
        /// Week number
        #[cfg_attr(feature = "serde", serde(rename = "toe_wn"))]
        pub toe_wn: u16,
        /// Clock reference time of week
        #[cfg_attr(feature = "serde", serde(rename = "toc_tow"))]
        pub toc_tow: f64,
        /// Clock reference week number
        #[cfg_attr(feature = "serde", serde(rename = "toc_wn"))]
        pub toc_wn: u16,
        /// Is valid?
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        /// Satellite is healthy?
        #[cfg_attr(feature = "serde", serde(rename = "healthy"))]
        pub healthy: u8,
        /// PRN being tracked
        #[cfg_attr(feature = "serde", serde(rename = "prn"))]
        pub prn: u8,
    }

    impl ConcreteMessage for MsgEphemerisDepA {
        const MESSAGE_TYPE: u16 = 26;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_DEP_A";
    }

    impl SbpMessage for MsgEphemerisDepA {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisDepA {
        fn friendly_name() -> &'static str {
            "EPH DEP A"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisDepA {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisDepA(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisDepA {
        const MIN_LEN: usize = <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.tgd)
                + WireFormat::len(&self.c_rs)
                + WireFormat::len(&self.c_rc)
                + WireFormat::len(&self.c_uc)
                + WireFormat::len(&self.c_us)
                + WireFormat::len(&self.c_ic)
                + WireFormat::len(&self.c_is)
                + WireFormat::len(&self.dn)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.inc_dot)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.toe_tow)
                + WireFormat::len(&self.toe_wn)
                + WireFormat::len(&self.toc_tow)
                + WireFormat::len(&self.toc_wn)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.healthy)
                + WireFormat::len(&self.prn)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.c_rs, buf);
            WireFormat::write(&self.c_rc, buf);
            WireFormat::write(&self.c_uc, buf);
            WireFormat::write(&self.c_us, buf);
            WireFormat::write(&self.c_ic, buf);
            WireFormat::write(&self.c_is, buf);
            WireFormat::write(&self.dn, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.inc_dot, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.toe_tow, buf);
            WireFormat::write(&self.toe_wn, buf);
            WireFormat::write(&self.toc_tow, buf);
            WireFormat::write(&self.toc_wn, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.healthy, buf);
            WireFormat::write(&self.prn, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisDepA {
                sender_id: None,
                tgd: WireFormat::parse_unchecked(buf),
                c_rs: WireFormat::parse_unchecked(buf),
                c_rc: WireFormat::parse_unchecked(buf),
                c_uc: WireFormat::parse_unchecked(buf),
                c_us: WireFormat::parse_unchecked(buf),
                c_ic: WireFormat::parse_unchecked(buf),
                c_is: WireFormat::parse_unchecked(buf),
                dn: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                inc_dot: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                toe_tow: WireFormat::parse_unchecked(buf),
                toe_wn: WireFormat::parse_unchecked(buf),
                toc_tow: WireFormat::parse_unchecked(buf),
                toc_wn: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                healthy: WireFormat::parse_unchecked(buf),
                prn: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_dep_b {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisDepB {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Group delay differential between L1 and L2
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: f64,
        /// Amplitude of the sine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rs"))]
        pub c_rs: f64,
        /// Amplitude of the cosine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rc"))]
        pub c_rc: f64,
        /// Amplitude of the cosine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_uc"))]
        pub c_uc: f64,
        /// Amplitude of the sine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_us"))]
        pub c_us: f64,
        /// Amplitude of the cosine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_ic"))]
        pub c_ic: f64,
        /// Amplitude of the sine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_is"))]
        pub c_is: f64,
        /// Mean motion difference
        #[cfg_attr(feature = "serde", serde(rename = "dn"))]
        pub dn: f64,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Inclination first derivative
        #[cfg_attr(feature = "serde", serde(rename = "inc_dot"))]
        pub inc_dot: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f64,
        /// Polynomial clock correction coefficient (rate of clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f64,
        /// Time of week
        #[cfg_attr(feature = "serde", serde(rename = "toe_tow"))]
        pub toe_tow: f64,
        /// Week number
        #[cfg_attr(feature = "serde", serde(rename = "toe_wn"))]
        pub toe_wn: u16,
        /// Clock reference time of week
        #[cfg_attr(feature = "serde", serde(rename = "toc_tow"))]
        pub toc_tow: f64,
        /// Clock reference week number
        #[cfg_attr(feature = "serde", serde(rename = "toc_wn"))]
        pub toc_wn: u16,
        /// Is valid?
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        /// Satellite is healthy?
        #[cfg_attr(feature = "serde", serde(rename = "healthy"))]
        pub healthy: u8,
        /// PRN being tracked
        #[cfg_attr(feature = "serde", serde(rename = "prn"))]
        pub prn: u8,
        /// Issue of ephemeris data
        #[cfg_attr(feature = "serde", serde(rename = "iode"))]
        pub iode: u8,
    }

    impl ConcreteMessage for MsgEphemerisDepB {
        const MESSAGE_TYPE: u16 = 70;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_DEP_B";
    }

    impl SbpMessage for MsgEphemerisDepB {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisDepB {
        fn friendly_name() -> &'static str {
            "EPH DEP B"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisDepB {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisDepB(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisDepB {
        const MIN_LEN: usize = <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.tgd)
                + WireFormat::len(&self.c_rs)
                + WireFormat::len(&self.c_rc)
                + WireFormat::len(&self.c_uc)
                + WireFormat::len(&self.c_us)
                + WireFormat::len(&self.c_ic)
                + WireFormat::len(&self.c_is)
                + WireFormat::len(&self.dn)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.inc_dot)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.toe_tow)
                + WireFormat::len(&self.toe_wn)
                + WireFormat::len(&self.toc_tow)
                + WireFormat::len(&self.toc_wn)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.healthy)
                + WireFormat::len(&self.prn)
                + WireFormat::len(&self.iode)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.c_rs, buf);
            WireFormat::write(&self.c_rc, buf);
            WireFormat::write(&self.c_uc, buf);
            WireFormat::write(&self.c_us, buf);
            WireFormat::write(&self.c_ic, buf);
            WireFormat::write(&self.c_is, buf);
            WireFormat::write(&self.dn, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.inc_dot, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.toe_tow, buf);
            WireFormat::write(&self.toe_wn, buf);
            WireFormat::write(&self.toc_tow, buf);
            WireFormat::write(&self.toc_wn, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.healthy, buf);
            WireFormat::write(&self.prn, buf);
            WireFormat::write(&self.iode, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisDepB {
                sender_id: None,
                tgd: WireFormat::parse_unchecked(buf),
                c_rs: WireFormat::parse_unchecked(buf),
                c_rc: WireFormat::parse_unchecked(buf),
                c_uc: WireFormat::parse_unchecked(buf),
                c_us: WireFormat::parse_unchecked(buf),
                c_ic: WireFormat::parse_unchecked(buf),
                c_is: WireFormat::parse_unchecked(buf),
                dn: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                inc_dot: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                toe_tow: WireFormat::parse_unchecked(buf),
                toe_wn: WireFormat::parse_unchecked(buf),
                toc_tow: WireFormat::parse_unchecked(buf),
                toc_wn: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                healthy: WireFormat::parse_unchecked(buf),
                prn: WireFormat::parse_unchecked(buf),
                iode: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_dep_c {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisDepC {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Group delay differential between L1 and L2
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: f64,
        /// Amplitude of the sine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rs"))]
        pub c_rs: f64,
        /// Amplitude of the cosine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rc"))]
        pub c_rc: f64,
        /// Amplitude of the cosine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_uc"))]
        pub c_uc: f64,
        /// Amplitude of the sine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_us"))]
        pub c_us: f64,
        /// Amplitude of the cosine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_ic"))]
        pub c_ic: f64,
        /// Amplitude of the sine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_is"))]
        pub c_is: f64,
        /// Mean motion difference
        #[cfg_attr(feature = "serde", serde(rename = "dn"))]
        pub dn: f64,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Inclination first derivative
        #[cfg_attr(feature = "serde", serde(rename = "inc_dot"))]
        pub inc_dot: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f64,
        /// Polynomial clock correction coefficient (rate of clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f64,
        /// Time of week
        #[cfg_attr(feature = "serde", serde(rename = "toe_tow"))]
        pub toe_tow: f64,
        /// Week number
        #[cfg_attr(feature = "serde", serde(rename = "toe_wn"))]
        pub toe_wn: u16,
        /// Clock reference time of week
        #[cfg_attr(feature = "serde", serde(rename = "toc_tow"))]
        pub toc_tow: f64,
        /// Clock reference week number
        #[cfg_attr(feature = "serde", serde(rename = "toc_wn"))]
        pub toc_wn: u16,
        /// Is valid?
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        /// Satellite is healthy?
        #[cfg_attr(feature = "serde", serde(rename = "healthy"))]
        pub healthy: u8,
        /// GNSS signal identifier
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignalDep,
        /// Issue of ephemeris data
        #[cfg_attr(feature = "serde", serde(rename = "iode"))]
        pub iode: u8,
        /// Issue of clock data
        #[cfg_attr(feature = "serde", serde(rename = "iodc"))]
        pub iodc: u16,
        /// Reserved field
        #[cfg_attr(feature = "serde", serde(rename = "reserved"))]
        pub reserved: u32,
    }

    impl ConcreteMessage for MsgEphemerisDepC {
        const MESSAGE_TYPE: u16 = 71;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_DEP_C";
    }

    impl SbpMessage for MsgEphemerisDepC {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisDepC {
        fn friendly_name() -> &'static str {
            "EPH DEP C"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisDepC {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisDepC(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisDepC {
        const MIN_LEN: usize = <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <GnssSignalDep as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u32 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.tgd)
                + WireFormat::len(&self.c_rs)
                + WireFormat::len(&self.c_rc)
                + WireFormat::len(&self.c_uc)
                + WireFormat::len(&self.c_us)
                + WireFormat::len(&self.c_ic)
                + WireFormat::len(&self.c_is)
                + WireFormat::len(&self.dn)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.inc_dot)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.toe_tow)
                + WireFormat::len(&self.toe_wn)
                + WireFormat::len(&self.toc_tow)
                + WireFormat::len(&self.toc_wn)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.healthy)
                + WireFormat::len(&self.sid)
                + WireFormat::len(&self.iode)
                + WireFormat::len(&self.iodc)
                + WireFormat::len(&self.reserved)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.c_rs, buf);
            WireFormat::write(&self.c_rc, buf);
            WireFormat::write(&self.c_uc, buf);
            WireFormat::write(&self.c_us, buf);
            WireFormat::write(&self.c_ic, buf);
            WireFormat::write(&self.c_is, buf);
            WireFormat::write(&self.dn, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.inc_dot, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.toe_tow, buf);
            WireFormat::write(&self.toe_wn, buf);
            WireFormat::write(&self.toc_tow, buf);
            WireFormat::write(&self.toc_wn, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.healthy, buf);
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.iode, buf);
            WireFormat::write(&self.iodc, buf);
            WireFormat::write(&self.reserved, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisDepC {
                sender_id: None,
                tgd: WireFormat::parse_unchecked(buf),
                c_rs: WireFormat::parse_unchecked(buf),
                c_rc: WireFormat::parse_unchecked(buf),
                c_uc: WireFormat::parse_unchecked(buf),
                c_us: WireFormat::parse_unchecked(buf),
                c_ic: WireFormat::parse_unchecked(buf),
                c_is: WireFormat::parse_unchecked(buf),
                dn: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                inc_dot: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                toe_tow: WireFormat::parse_unchecked(buf),
                toe_wn: WireFormat::parse_unchecked(buf),
                toc_tow: WireFormat::parse_unchecked(buf),
                toc_wn: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                healthy: WireFormat::parse_unchecked(buf),
                sid: WireFormat::parse_unchecked(buf),
                iode: WireFormat::parse_unchecked(buf),
                iodc: WireFormat::parse_unchecked(buf),
                reserved: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_dep_d {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisDepD {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Group delay differential between L1 and L2
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: f64,
        /// Amplitude of the sine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rs"))]
        pub c_rs: f64,
        /// Amplitude of the cosine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rc"))]
        pub c_rc: f64,
        /// Amplitude of the cosine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_uc"))]
        pub c_uc: f64,
        /// Amplitude of the sine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_us"))]
        pub c_us: f64,
        /// Amplitude of the cosine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_ic"))]
        pub c_ic: f64,
        /// Amplitude of the sine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_is"))]
        pub c_is: f64,
        /// Mean motion difference
        #[cfg_attr(feature = "serde", serde(rename = "dn"))]
        pub dn: f64,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Inclination first derivative
        #[cfg_attr(feature = "serde", serde(rename = "inc_dot"))]
        pub inc_dot: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f64,
        /// Polynomial clock correction coefficient (rate of clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f64,
        /// Time of week
        #[cfg_attr(feature = "serde", serde(rename = "toe_tow"))]
        pub toe_tow: f64,
        /// Week number
        #[cfg_attr(feature = "serde", serde(rename = "toe_wn"))]
        pub toe_wn: u16,
        /// Clock reference time of week
        #[cfg_attr(feature = "serde", serde(rename = "toc_tow"))]
        pub toc_tow: f64,
        /// Clock reference week number
        #[cfg_attr(feature = "serde", serde(rename = "toc_wn"))]
        pub toc_wn: u16,
        /// Is valid?
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        /// Satellite is healthy?
        #[cfg_attr(feature = "serde", serde(rename = "healthy"))]
        pub healthy: u8,
        /// GNSS signal identifier
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignalDep,
        /// Issue of ephemeris data
        #[cfg_attr(feature = "serde", serde(rename = "iode"))]
        pub iode: u8,
        /// Issue of clock data
        #[cfg_attr(feature = "serde", serde(rename = "iodc"))]
        pub iodc: u16,
        /// Reserved field
        #[cfg_attr(feature = "serde", serde(rename = "reserved"))]
        pub reserved: u32,
    }

    impl ConcreteMessage for MsgEphemerisDepD {
        const MESSAGE_TYPE: u16 = 128;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_DEP_D";
    }

    impl SbpMessage for MsgEphemerisDepD {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisDepD {
        fn friendly_name() -> &'static str {
            "EPH DEP D"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisDepD {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisDepD(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisDepD {
        const MIN_LEN: usize = <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <GnssSignalDep as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u32 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.tgd)
                + WireFormat::len(&self.c_rs)
                + WireFormat::len(&self.c_rc)
                + WireFormat::len(&self.c_uc)
                + WireFormat::len(&self.c_us)
                + WireFormat::len(&self.c_ic)
                + WireFormat::len(&self.c_is)
                + WireFormat::len(&self.dn)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.inc_dot)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.toe_tow)
                + WireFormat::len(&self.toe_wn)
                + WireFormat::len(&self.toc_tow)
                + WireFormat::len(&self.toc_wn)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.healthy)
                + WireFormat::len(&self.sid)
                + WireFormat::len(&self.iode)
                + WireFormat::len(&self.iodc)
                + WireFormat::len(&self.reserved)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.c_rs, buf);
            WireFormat::write(&self.c_rc, buf);
            WireFormat::write(&self.c_uc, buf);
            WireFormat::write(&self.c_us, buf);
            WireFormat::write(&self.c_ic, buf);
            WireFormat::write(&self.c_is, buf);
            WireFormat::write(&self.dn, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.inc_dot, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.toe_tow, buf);
            WireFormat::write(&self.toe_wn, buf);
            WireFormat::write(&self.toc_tow, buf);
            WireFormat::write(&self.toc_wn, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.healthy, buf);
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.iode, buf);
            WireFormat::write(&self.iodc, buf);
            WireFormat::write(&self.reserved, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisDepD {
                sender_id: None,
                tgd: WireFormat::parse_unchecked(buf),
                c_rs: WireFormat::parse_unchecked(buf),
                c_rc: WireFormat::parse_unchecked(buf),
                c_uc: WireFormat::parse_unchecked(buf),
                c_us: WireFormat::parse_unchecked(buf),
                c_ic: WireFormat::parse_unchecked(buf),
                c_is: WireFormat::parse_unchecked(buf),
                dn: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                inc_dot: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                toe_tow: WireFormat::parse_unchecked(buf),
                toe_wn: WireFormat::parse_unchecked(buf),
                toc_tow: WireFormat::parse_unchecked(buf),
                toc_wn: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                healthy: WireFormat::parse_unchecked(buf),
                sid: WireFormat::parse_unchecked(buf),
                iode: WireFormat::parse_unchecked(buf),
                iodc: WireFormat::parse_unchecked(buf),
                reserved: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_gal {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Satellite broadcast ephemeris for Galileo
    ///
    /// The ephemeris message returns a set of satellite orbit parameters that is
    /// used to calculate Galileo satellite position, velocity, and clock offset.
    /// Please see the Signal In Space ICD OS SIS ICD, Issue 1.3, December 2016
    /// for more details.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisGal {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContent,
        /// E1-E5a Broadcast Group Delay
        #[cfg_attr(feature = "serde", serde(rename = "bgd_e1e5a"))]
        pub bgd_e1e5a: f32,
        /// E1-E5b Broadcast Group Delay
        #[cfg_attr(feature = "serde", serde(rename = "bgd_e1e5b"))]
        pub bgd_e1e5b: f32,
        /// Amplitude of the sine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rs"))]
        pub c_rs: f32,
        /// Amplitude of the cosine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rc"))]
        pub c_rc: f32,
        /// Amplitude of the cosine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_uc"))]
        pub c_uc: f32,
        /// Amplitude of the sine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_us"))]
        pub c_us: f32,
        /// Amplitude of the cosine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_ic"))]
        pub c_ic: f32,
        /// Amplitude of the sine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_is"))]
        pub c_is: f32,
        /// Mean motion difference
        #[cfg_attr(feature = "serde", serde(rename = "dn"))]
        pub dn: f64,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Inclination first derivative
        #[cfg_attr(feature = "serde", serde(rename = "inc_dot"))]
        pub inc_dot: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f64,
        /// Polynomial clock correction coefficient (rate of clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f32,
        /// Clock reference
        #[cfg_attr(feature = "serde", serde(rename = "toc"))]
        pub toc: GpsTimeSec,
        /// Issue of data (IODnav)
        #[cfg_attr(feature = "serde", serde(rename = "iode"))]
        pub iode: u16,
        /// Issue of data (IODnav). Always equal to iode
        #[cfg_attr(feature = "serde", serde(rename = "iodc"))]
        pub iodc: u16,
        /// 0=I/NAV, 1=F/NAV
        #[cfg_attr(feature = "serde", serde(rename = "source"))]
        pub source: u8,
    }

    impl ConcreteMessage for MsgEphemerisGal {
        const MESSAGE_TYPE: u16 = 141;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_GAL";
    }

    impl SbpMessage for MsgEphemerisGal {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisGal {
        fn friendly_name() -> &'static str {
            "EPH GAL"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisGal {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisGal(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisGal {
        const MIN_LEN: usize = <EphemerisCommonContent as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.bgd_e1e5a)
                + WireFormat::len(&self.bgd_e1e5b)
                + WireFormat::len(&self.c_rs)
                + WireFormat::len(&self.c_rc)
                + WireFormat::len(&self.c_uc)
                + WireFormat::len(&self.c_us)
                + WireFormat::len(&self.c_ic)
                + WireFormat::len(&self.c_is)
                + WireFormat::len(&self.dn)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.inc_dot)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.toc)
                + WireFormat::len(&self.iode)
                + WireFormat::len(&self.iodc)
                + WireFormat::len(&self.source)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.bgd_e1e5a, buf);
            WireFormat::write(&self.bgd_e1e5b, buf);
            WireFormat::write(&self.c_rs, buf);
            WireFormat::write(&self.c_rc, buf);
            WireFormat::write(&self.c_uc, buf);
            WireFormat::write(&self.c_us, buf);
            WireFormat::write(&self.c_ic, buf);
            WireFormat::write(&self.c_is, buf);
            WireFormat::write(&self.dn, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.inc_dot, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.toc, buf);
            WireFormat::write(&self.iode, buf);
            WireFormat::write(&self.iodc, buf);
            WireFormat::write(&self.source, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisGal {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                bgd_e1e5a: WireFormat::parse_unchecked(buf),
                bgd_e1e5b: WireFormat::parse_unchecked(buf),
                c_rs: WireFormat::parse_unchecked(buf),
                c_rc: WireFormat::parse_unchecked(buf),
                c_uc: WireFormat::parse_unchecked(buf),
                c_us: WireFormat::parse_unchecked(buf),
                c_ic: WireFormat::parse_unchecked(buf),
                c_is: WireFormat::parse_unchecked(buf),
                dn: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                inc_dot: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                toc: WireFormat::parse_unchecked(buf),
                iode: WireFormat::parse_unchecked(buf),
                iodc: WireFormat::parse_unchecked(buf),
                source: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_gal_dep_a {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisGalDepA {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContent,
        /// E1-E5a Broadcast Group Delay
        #[cfg_attr(feature = "serde", serde(rename = "bgd_e1e5a"))]
        pub bgd_e1e5a: f32,
        /// E1-E5b Broadcast Group Delay
        #[cfg_attr(feature = "serde", serde(rename = "bgd_e1e5b"))]
        pub bgd_e1e5b: f32,
        /// Amplitude of the sine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rs"))]
        pub c_rs: f32,
        /// Amplitude of the cosine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rc"))]
        pub c_rc: f32,
        /// Amplitude of the cosine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_uc"))]
        pub c_uc: f32,
        /// Amplitude of the sine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_us"))]
        pub c_us: f32,
        /// Amplitude of the cosine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_ic"))]
        pub c_ic: f32,
        /// Amplitude of the sine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_is"))]
        pub c_is: f32,
        /// Mean motion difference
        #[cfg_attr(feature = "serde", serde(rename = "dn"))]
        pub dn: f64,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Inclination first derivative
        #[cfg_attr(feature = "serde", serde(rename = "inc_dot"))]
        pub inc_dot: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f64,
        /// Polynomial clock correction coefficient (rate of clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f32,
        /// Clock reference
        #[cfg_attr(feature = "serde", serde(rename = "toc"))]
        pub toc: GpsTimeSec,
        /// Issue of data (IODnav)
        #[cfg_attr(feature = "serde", serde(rename = "iode"))]
        pub iode: u16,
        /// Issue of data (IODnav). Always equal to iode
        #[cfg_attr(feature = "serde", serde(rename = "iodc"))]
        pub iodc: u16,
    }

    impl ConcreteMessage for MsgEphemerisGalDepA {
        const MESSAGE_TYPE: u16 = 149;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_GAL_DEP_A";
    }

    impl SbpMessage for MsgEphemerisGalDepA {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisGalDepA {
        fn friendly_name() -> &'static str {
            "EPH GAL DEP A"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisGalDepA {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisGalDepA(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisGalDepA {
        const MIN_LEN: usize = <EphemerisCommonContent as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.bgd_e1e5a)
                + WireFormat::len(&self.bgd_e1e5b)
                + WireFormat::len(&self.c_rs)
                + WireFormat::len(&self.c_rc)
                + WireFormat::len(&self.c_uc)
                + WireFormat::len(&self.c_us)
                + WireFormat::len(&self.c_ic)
                + WireFormat::len(&self.c_is)
                + WireFormat::len(&self.dn)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.inc_dot)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.toc)
                + WireFormat::len(&self.iode)
                + WireFormat::len(&self.iodc)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.bgd_e1e5a, buf);
            WireFormat::write(&self.bgd_e1e5b, buf);
            WireFormat::write(&self.c_rs, buf);
            WireFormat::write(&self.c_rc, buf);
            WireFormat::write(&self.c_uc, buf);
            WireFormat::write(&self.c_us, buf);
            WireFormat::write(&self.c_ic, buf);
            WireFormat::write(&self.c_is, buf);
            WireFormat::write(&self.dn, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.inc_dot, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.toc, buf);
            WireFormat::write(&self.iode, buf);
            WireFormat::write(&self.iodc, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisGalDepA {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                bgd_e1e5a: WireFormat::parse_unchecked(buf),
                bgd_e1e5b: WireFormat::parse_unchecked(buf),
                c_rs: WireFormat::parse_unchecked(buf),
                c_rc: WireFormat::parse_unchecked(buf),
                c_uc: WireFormat::parse_unchecked(buf),
                c_us: WireFormat::parse_unchecked(buf),
                c_ic: WireFormat::parse_unchecked(buf),
                c_is: WireFormat::parse_unchecked(buf),
                dn: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                inc_dot: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                toc: WireFormat::parse_unchecked(buf),
                iode: WireFormat::parse_unchecked(buf),
                iodc: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_glo {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Satellite broadcast ephemeris for GLO
    ///
    /// The ephemeris message returns a set of satellite orbit parameters that is
    /// used to calculate GLO satellite position, velocity, and clock offset.
    /// Please see the GLO ICD 5.1 "Table 4.5 Characteristics of words of
    /// immediate information (ephemeris parameters)" for more details.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisGlo {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContent,
        /// Relative deviation of predicted carrier frequency from nominal
        #[cfg_attr(feature = "serde", serde(rename = "gamma"))]
        pub gamma: f32,
        /// Correction to the SV time
        #[cfg_attr(feature = "serde", serde(rename = "tau"))]
        pub tau: f32,
        /// Equipment delay between L1 and L2
        #[cfg_attr(feature = "serde", serde(rename = "d_tau"))]
        pub d_tau: f32,
        /// Position of the SV at tb in PZ-90.02 coordinates system
        #[cfg_attr(feature = "serde", serde(rename = "pos"))]
        pub pos: [f64; 3],
        /// Velocity vector of the SV at tb in PZ-90.02 coordinates system
        #[cfg_attr(feature = "serde", serde(rename = "vel"))]
        pub vel: [f64; 3],
        /// Acceleration vector of the SV at tb in PZ-90.02 coordinates sys
        #[cfg_attr(feature = "serde", serde(rename = "acc"))]
        pub acc: [f32; 3],
        /// Frequency slot. FCN+8 (that is \[1..14\]). 0 or 0xFF for invalid
        #[cfg_attr(feature = "serde", serde(rename = "fcn"))]
        pub fcn: u8,
        /// Issue of data. Equal to the 7 bits of the immediate data word t_b
        #[cfg_attr(feature = "serde", serde(rename = "iod"))]
        pub iod: u8,
    }

    impl ConcreteMessage for MsgEphemerisGlo {
        const MESSAGE_TYPE: u16 = 139;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_GLO";
    }

    impl SbpMessage for MsgEphemerisGlo {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisGlo {
        fn friendly_name() -> &'static str {
            "EPH GLO"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisGlo {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisGlo(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisGlo {
        const MIN_LEN: usize = <EphemerisCommonContent as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f32; 3] as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.gamma)
                + WireFormat::len(&self.tau)
                + WireFormat::len(&self.d_tau)
                + WireFormat::len(&self.pos)
                + WireFormat::len(&self.vel)
                + WireFormat::len(&self.acc)
                + WireFormat::len(&self.fcn)
                + WireFormat::len(&self.iod)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.gamma, buf);
            WireFormat::write(&self.tau, buf);
            WireFormat::write(&self.d_tau, buf);
            WireFormat::write(&self.pos, buf);
            WireFormat::write(&self.vel, buf);
            WireFormat::write(&self.acc, buf);
            WireFormat::write(&self.fcn, buf);
            WireFormat::write(&self.iod, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisGlo {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                gamma: WireFormat::parse_unchecked(buf),
                tau: WireFormat::parse_unchecked(buf),
                d_tau: WireFormat::parse_unchecked(buf),
                pos: WireFormat::parse_unchecked(buf),
                vel: WireFormat::parse_unchecked(buf),
                acc: WireFormat::parse_unchecked(buf),
                fcn: WireFormat::parse_unchecked(buf),
                iod: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_glo_dep_a {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisGloDepA {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContentDepA,
        /// Relative deviation of predicted carrier frequency from nominal
        #[cfg_attr(feature = "serde", serde(rename = "gamma"))]
        pub gamma: f64,
        /// Correction to the SV time
        #[cfg_attr(feature = "serde", serde(rename = "tau"))]
        pub tau: f64,
        /// Position of the SV at tb in PZ-90.02 coordinates system
        #[cfg_attr(feature = "serde", serde(rename = "pos"))]
        pub pos: [f64; 3],
        /// Velocity vector of the SV at tb in PZ-90.02 coordinates system
        #[cfg_attr(feature = "serde", serde(rename = "vel"))]
        pub vel: [f64; 3],
        /// Acceleration vector of the SV at tb in PZ-90.02 coordinates sys
        #[cfg_attr(feature = "serde", serde(rename = "acc"))]
        pub acc: [f64; 3],
    }

    impl ConcreteMessage for MsgEphemerisGloDepA {
        const MESSAGE_TYPE: u16 = 131;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_GLO_DEP_A";
    }

    impl SbpMessage for MsgEphemerisGloDepA {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisGloDepA {
        fn friendly_name() -> &'static str {
            "EPH GLO DEP A"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisGloDepA {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisGloDepA(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisGloDepA {
        const MIN_LEN: usize = <EphemerisCommonContentDepA as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.gamma)
                + WireFormat::len(&self.tau)
                + WireFormat::len(&self.pos)
                + WireFormat::len(&self.vel)
                + WireFormat::len(&self.acc)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.gamma, buf);
            WireFormat::write(&self.tau, buf);
            WireFormat::write(&self.pos, buf);
            WireFormat::write(&self.vel, buf);
            WireFormat::write(&self.acc, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisGloDepA {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                gamma: WireFormat::parse_unchecked(buf),
                tau: WireFormat::parse_unchecked(buf),
                pos: WireFormat::parse_unchecked(buf),
                vel: WireFormat::parse_unchecked(buf),
                acc: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_glo_dep_b {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisGloDepB {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContentDepB,
        /// Relative deviation of predicted carrier frequency from nominal
        #[cfg_attr(feature = "serde", serde(rename = "gamma"))]
        pub gamma: f64,
        /// Correction to the SV time
        #[cfg_attr(feature = "serde", serde(rename = "tau"))]
        pub tau: f64,
        /// Position of the SV at tb in PZ-90.02 coordinates system
        #[cfg_attr(feature = "serde", serde(rename = "pos"))]
        pub pos: [f64; 3],
        /// Velocity vector of the SV at tb in PZ-90.02 coordinates system
        #[cfg_attr(feature = "serde", serde(rename = "vel"))]
        pub vel: [f64; 3],
        /// Acceleration vector of the SV at tb in PZ-90.02 coordinates sys
        #[cfg_attr(feature = "serde", serde(rename = "acc"))]
        pub acc: [f64; 3],
    }

    impl ConcreteMessage for MsgEphemerisGloDepB {
        const MESSAGE_TYPE: u16 = 133;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_GLO_DEP_B";
    }

    impl SbpMessage for MsgEphemerisGloDepB {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisGloDepB {
        fn friendly_name() -> &'static str {
            "EPH GLO DEP B"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisGloDepB {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisGloDepB(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisGloDepB {
        const MIN_LEN: usize = <EphemerisCommonContentDepB as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.gamma)
                + WireFormat::len(&self.tau)
                + WireFormat::len(&self.pos)
                + WireFormat::len(&self.vel)
                + WireFormat::len(&self.acc)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.gamma, buf);
            WireFormat::write(&self.tau, buf);
            WireFormat::write(&self.pos, buf);
            WireFormat::write(&self.vel, buf);
            WireFormat::write(&self.acc, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisGloDepB {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                gamma: WireFormat::parse_unchecked(buf),
                tau: WireFormat::parse_unchecked(buf),
                pos: WireFormat::parse_unchecked(buf),
                vel: WireFormat::parse_unchecked(buf),
                acc: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_glo_dep_c {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// The ephemeris message returns a set of satellite orbit parameters that is
    /// used to calculate GLO satellite position, velocity, and clock offset.
    /// Please see the GLO ICD 5.1 "Table 4.5 Characteristics of words of
    /// immediate information (ephemeris parameters)" for more details.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisGloDepC {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContentDepB,
        /// Relative deviation of predicted carrier frequency from nominal
        #[cfg_attr(feature = "serde", serde(rename = "gamma"))]
        pub gamma: f64,
        /// Correction to the SV time
        #[cfg_attr(feature = "serde", serde(rename = "tau"))]
        pub tau: f64,
        /// Equipment delay between L1 and L2
        #[cfg_attr(feature = "serde", serde(rename = "d_tau"))]
        pub d_tau: f64,
        /// Position of the SV at tb in PZ-90.02 coordinates system
        #[cfg_attr(feature = "serde", serde(rename = "pos"))]
        pub pos: [f64; 3],
        /// Velocity vector of the SV at tb in PZ-90.02 coordinates system
        #[cfg_attr(feature = "serde", serde(rename = "vel"))]
        pub vel: [f64; 3],
        /// Acceleration vector of the SV at tb in PZ-90.02 coordinates sys
        #[cfg_attr(feature = "serde", serde(rename = "acc"))]
        pub acc: [f64; 3],
        /// Frequency slot. FCN+8 (that is \[1..14\]). 0 or 0xFF for invalid
        #[cfg_attr(feature = "serde", serde(rename = "fcn"))]
        pub fcn: u8,
    }

    impl ConcreteMessage for MsgEphemerisGloDepC {
        const MESSAGE_TYPE: u16 = 135;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_GLO_DEP_C";
    }

    impl SbpMessage for MsgEphemerisGloDepC {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisGloDepC {
        fn friendly_name() -> &'static str {
            "EPH GLO DEP C"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisGloDepC {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisGloDepC(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisGloDepC {
        const MIN_LEN: usize = <EphemerisCommonContentDepB as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.gamma)
                + WireFormat::len(&self.tau)
                + WireFormat::len(&self.d_tau)
                + WireFormat::len(&self.pos)
                + WireFormat::len(&self.vel)
                + WireFormat::len(&self.acc)
                + WireFormat::len(&self.fcn)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.gamma, buf);
            WireFormat::write(&self.tau, buf);
            WireFormat::write(&self.d_tau, buf);
            WireFormat::write(&self.pos, buf);
            WireFormat::write(&self.vel, buf);
            WireFormat::write(&self.acc, buf);
            WireFormat::write(&self.fcn, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisGloDepC {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                gamma: WireFormat::parse_unchecked(buf),
                tau: WireFormat::parse_unchecked(buf),
                d_tau: WireFormat::parse_unchecked(buf),
                pos: WireFormat::parse_unchecked(buf),
                vel: WireFormat::parse_unchecked(buf),
                acc: WireFormat::parse_unchecked(buf),
                fcn: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_glo_dep_d {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// This observation message has been deprecated in favor of ephemeris message
    /// using floats for size reduction.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisGloDepD {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContentDepB,
        /// Relative deviation of predicted carrier frequency from nominal
        #[cfg_attr(feature = "serde", serde(rename = "gamma"))]
        pub gamma: f64,
        /// Correction to the SV time
        #[cfg_attr(feature = "serde", serde(rename = "tau"))]
        pub tau: f64,
        /// Equipment delay between L1 and L2
        #[cfg_attr(feature = "serde", serde(rename = "d_tau"))]
        pub d_tau: f64,
        /// Position of the SV at tb in PZ-90.02 coordinates system
        #[cfg_attr(feature = "serde", serde(rename = "pos"))]
        pub pos: [f64; 3],
        /// Velocity vector of the SV at tb in PZ-90.02 coordinates system
        #[cfg_attr(feature = "serde", serde(rename = "vel"))]
        pub vel: [f64; 3],
        /// Acceleration vector of the SV at tb in PZ-90.02 coordinates sys
        #[cfg_attr(feature = "serde", serde(rename = "acc"))]
        pub acc: [f64; 3],
        /// Frequency slot. FCN+8 (that is \[1..14\]). 0 or 0xFF for invalid
        #[cfg_attr(feature = "serde", serde(rename = "fcn"))]
        pub fcn: u8,
        /// Issue of data. Equal to the 7 bits of the immediate data word t_b
        #[cfg_attr(feature = "serde", serde(rename = "iod"))]
        pub iod: u8,
    }

    impl ConcreteMessage for MsgEphemerisGloDepD {
        const MESSAGE_TYPE: u16 = 136;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_GLO_DEP_D";
    }

    impl SbpMessage for MsgEphemerisGloDepD {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisGloDepD {
        fn friendly_name() -> &'static str {
            "EPH GLO DEP D"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisGloDepD {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisGloDepD(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisGloDepD {
        const MIN_LEN: usize = <EphemerisCommonContentDepB as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.gamma)
                + WireFormat::len(&self.tau)
                + WireFormat::len(&self.d_tau)
                + WireFormat::len(&self.pos)
                + WireFormat::len(&self.vel)
                + WireFormat::len(&self.acc)
                + WireFormat::len(&self.fcn)
                + WireFormat::len(&self.iod)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.gamma, buf);
            WireFormat::write(&self.tau, buf);
            WireFormat::write(&self.d_tau, buf);
            WireFormat::write(&self.pos, buf);
            WireFormat::write(&self.vel, buf);
            WireFormat::write(&self.acc, buf);
            WireFormat::write(&self.fcn, buf);
            WireFormat::write(&self.iod, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisGloDepD {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                gamma: WireFormat::parse_unchecked(buf),
                tau: WireFormat::parse_unchecked(buf),
                d_tau: WireFormat::parse_unchecked(buf),
                pos: WireFormat::parse_unchecked(buf),
                vel: WireFormat::parse_unchecked(buf),
                acc: WireFormat::parse_unchecked(buf),
                fcn: WireFormat::parse_unchecked(buf),
                iod: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_gps {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Satellite broadcast ephemeris for GPS
    ///
    /// The ephemeris message returns a set of satellite orbit parameters that is
    /// used to calculate GPS satellite position, velocity, and clock offset.
    /// Please see the Navstar GPS Space Segment/Navigation user interfaces (ICD-
    /// GPS-200, Table 20-III) for more details.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisGps {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContent,
        /// Group delay differential between L1 and L2
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: f32,
        /// Amplitude of the sine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rs"))]
        pub c_rs: f32,
        /// Amplitude of the cosine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rc"))]
        pub c_rc: f32,
        /// Amplitude of the cosine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_uc"))]
        pub c_uc: f32,
        /// Amplitude of the sine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_us"))]
        pub c_us: f32,
        /// Amplitude of the cosine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_ic"))]
        pub c_ic: f32,
        /// Amplitude of the sine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_is"))]
        pub c_is: f32,
        /// Mean motion difference
        #[cfg_attr(feature = "serde", serde(rename = "dn"))]
        pub dn: f64,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Inclination first derivative
        #[cfg_attr(feature = "serde", serde(rename = "inc_dot"))]
        pub inc_dot: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f32,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f32,
        /// Polynomial clock correction coefficient (rate of clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f32,
        /// Clock reference
        #[cfg_attr(feature = "serde", serde(rename = "toc"))]
        pub toc: GpsTimeSec,
        /// Issue of ephemeris data
        #[cfg_attr(feature = "serde", serde(rename = "iode"))]
        pub iode: u8,
        /// Issue of clock data
        #[cfg_attr(feature = "serde", serde(rename = "iodc"))]
        pub iodc: u16,
    }

    impl ConcreteMessage for MsgEphemerisGps {
        const MESSAGE_TYPE: u16 = 138;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_GPS";
    }

    impl SbpMessage for MsgEphemerisGps {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisGps {
        fn friendly_name() -> &'static str {
            "EPH GPS"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisGps {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisGps(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisGps {
        const MIN_LEN: usize = <EphemerisCommonContent as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.tgd)
                + WireFormat::len(&self.c_rs)
                + WireFormat::len(&self.c_rc)
                + WireFormat::len(&self.c_uc)
                + WireFormat::len(&self.c_us)
                + WireFormat::len(&self.c_ic)
                + WireFormat::len(&self.c_is)
                + WireFormat::len(&self.dn)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.inc_dot)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.toc)
                + WireFormat::len(&self.iode)
                + WireFormat::len(&self.iodc)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.c_rs, buf);
            WireFormat::write(&self.c_rc, buf);
            WireFormat::write(&self.c_uc, buf);
            WireFormat::write(&self.c_us, buf);
            WireFormat::write(&self.c_ic, buf);
            WireFormat::write(&self.c_is, buf);
            WireFormat::write(&self.dn, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.inc_dot, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.toc, buf);
            WireFormat::write(&self.iode, buf);
            WireFormat::write(&self.iodc, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisGps {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                tgd: WireFormat::parse_unchecked(buf),
                c_rs: WireFormat::parse_unchecked(buf),
                c_rc: WireFormat::parse_unchecked(buf),
                c_uc: WireFormat::parse_unchecked(buf),
                c_us: WireFormat::parse_unchecked(buf),
                c_ic: WireFormat::parse_unchecked(buf),
                c_is: WireFormat::parse_unchecked(buf),
                dn: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                inc_dot: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                toc: WireFormat::parse_unchecked(buf),
                iode: WireFormat::parse_unchecked(buf),
                iodc: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_gps_dep_e {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisGpsDepE {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContentDepA,
        /// Group delay differential between L1 and L2
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: f64,
        /// Amplitude of the sine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rs"))]
        pub c_rs: f64,
        /// Amplitude of the cosine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rc"))]
        pub c_rc: f64,
        /// Amplitude of the cosine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_uc"))]
        pub c_uc: f64,
        /// Amplitude of the sine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_us"))]
        pub c_us: f64,
        /// Amplitude of the cosine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_ic"))]
        pub c_ic: f64,
        /// Amplitude of the sine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_is"))]
        pub c_is: f64,
        /// Mean motion difference
        #[cfg_attr(feature = "serde", serde(rename = "dn"))]
        pub dn: f64,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Inclination first derivative
        #[cfg_attr(feature = "serde", serde(rename = "inc_dot"))]
        pub inc_dot: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f64,
        /// Polynomial clock correction coefficient (rate of clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f64,
        /// Clock reference
        #[cfg_attr(feature = "serde", serde(rename = "toc"))]
        pub toc: GpsTimeDep,
        /// Issue of ephemeris data
        #[cfg_attr(feature = "serde", serde(rename = "iode"))]
        pub iode: u8,
        /// Issue of clock data
        #[cfg_attr(feature = "serde", serde(rename = "iodc"))]
        pub iodc: u16,
    }

    impl ConcreteMessage for MsgEphemerisGpsDepE {
        const MESSAGE_TYPE: u16 = 129;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_GPS_DEP_E";
    }

    impl SbpMessage for MsgEphemerisGpsDepE {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisGpsDepE {
        fn friendly_name() -> &'static str {
            "EPH GPS DEP E"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisGpsDepE {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisGpsDepE(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisGpsDepE {
        const MIN_LEN: usize = <EphemerisCommonContentDepA as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <GpsTimeDep as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.tgd)
                + WireFormat::len(&self.c_rs)
                + WireFormat::len(&self.c_rc)
                + WireFormat::len(&self.c_uc)
                + WireFormat::len(&self.c_us)
                + WireFormat::len(&self.c_ic)
                + WireFormat::len(&self.c_is)
                + WireFormat::len(&self.dn)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.inc_dot)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.toc)
                + WireFormat::len(&self.iode)
                + WireFormat::len(&self.iodc)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.c_rs, buf);
            WireFormat::write(&self.c_rc, buf);
            WireFormat::write(&self.c_uc, buf);
            WireFormat::write(&self.c_us, buf);
            WireFormat::write(&self.c_ic, buf);
            WireFormat::write(&self.c_is, buf);
            WireFormat::write(&self.dn, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.inc_dot, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.toc, buf);
            WireFormat::write(&self.iode, buf);
            WireFormat::write(&self.iodc, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisGpsDepE {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                tgd: WireFormat::parse_unchecked(buf),
                c_rs: WireFormat::parse_unchecked(buf),
                c_rc: WireFormat::parse_unchecked(buf),
                c_uc: WireFormat::parse_unchecked(buf),
                c_us: WireFormat::parse_unchecked(buf),
                c_ic: WireFormat::parse_unchecked(buf),
                c_is: WireFormat::parse_unchecked(buf),
                dn: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                inc_dot: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                toc: WireFormat::parse_unchecked(buf),
                iode: WireFormat::parse_unchecked(buf),
                iodc: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_gps_dep_f {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisGpsDepF {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContentDepB,
        /// Group delay differential between L1 and L2
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: f64,
        /// Amplitude of the sine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rs"))]
        pub c_rs: f64,
        /// Amplitude of the cosine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rc"))]
        pub c_rc: f64,
        /// Amplitude of the cosine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_uc"))]
        pub c_uc: f64,
        /// Amplitude of the sine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_us"))]
        pub c_us: f64,
        /// Amplitude of the cosine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_ic"))]
        pub c_ic: f64,
        /// Amplitude of the sine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_is"))]
        pub c_is: f64,
        /// Mean motion difference
        #[cfg_attr(feature = "serde", serde(rename = "dn"))]
        pub dn: f64,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Inclination first derivative
        #[cfg_attr(feature = "serde", serde(rename = "inc_dot"))]
        pub inc_dot: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f64,
        /// Polynomial clock correction coefficient (rate of clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f64,
        /// Clock reference
        #[cfg_attr(feature = "serde", serde(rename = "toc"))]
        pub toc: GpsTimeSec,
        /// Issue of ephemeris data
        #[cfg_attr(feature = "serde", serde(rename = "iode"))]
        pub iode: u8,
        /// Issue of clock data
        #[cfg_attr(feature = "serde", serde(rename = "iodc"))]
        pub iodc: u16,
    }

    impl ConcreteMessage for MsgEphemerisGpsDepF {
        const MESSAGE_TYPE: u16 = 134;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_GPS_DEP_F";
    }

    impl SbpMessage for MsgEphemerisGpsDepF {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisGpsDepF {
        fn friendly_name() -> &'static str {
            "EPH GPS DEP F"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisGpsDepF {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisGpsDepF(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisGpsDepF {
        const MIN_LEN: usize = <EphemerisCommonContentDepB as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.tgd)
                + WireFormat::len(&self.c_rs)
                + WireFormat::len(&self.c_rc)
                + WireFormat::len(&self.c_uc)
                + WireFormat::len(&self.c_us)
                + WireFormat::len(&self.c_ic)
                + WireFormat::len(&self.c_is)
                + WireFormat::len(&self.dn)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.inc_dot)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.toc)
                + WireFormat::len(&self.iode)
                + WireFormat::len(&self.iodc)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.c_rs, buf);
            WireFormat::write(&self.c_rc, buf);
            WireFormat::write(&self.c_uc, buf);
            WireFormat::write(&self.c_us, buf);
            WireFormat::write(&self.c_ic, buf);
            WireFormat::write(&self.c_is, buf);
            WireFormat::write(&self.dn, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.inc_dot, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.toc, buf);
            WireFormat::write(&self.iode, buf);
            WireFormat::write(&self.iodc, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisGpsDepF {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                tgd: WireFormat::parse_unchecked(buf),
                c_rs: WireFormat::parse_unchecked(buf),
                c_rc: WireFormat::parse_unchecked(buf),
                c_uc: WireFormat::parse_unchecked(buf),
                c_us: WireFormat::parse_unchecked(buf),
                c_ic: WireFormat::parse_unchecked(buf),
                c_is: WireFormat::parse_unchecked(buf),
                dn: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                inc_dot: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                toc: WireFormat::parse_unchecked(buf),
                iode: WireFormat::parse_unchecked(buf),
                iodc: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_qzss {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Satellite broadcast ephemeris for QZSS
    ///
    /// The ephemeris message returns a set of satellite orbit parameters that is
    /// used to calculate QZSS satellite position, velocity, and clock offset.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisQzss {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContent,
        /// Group delay differential between L1 and L2
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: f32,
        /// Amplitude of the sine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rs"))]
        pub c_rs: f32,
        /// Amplitude of the cosine harmonic correction term to the orbit radius
        #[cfg_attr(feature = "serde", serde(rename = "c_rc"))]
        pub c_rc: f32,
        /// Amplitude of the cosine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_uc"))]
        pub c_uc: f32,
        /// Amplitude of the sine harmonic correction term to the argument of
        /// latitude
        #[cfg_attr(feature = "serde", serde(rename = "c_us"))]
        pub c_us: f32,
        /// Amplitude of the cosine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_ic"))]
        pub c_ic: f32,
        /// Amplitude of the sine harmonic correction term to the angle of
        /// inclination
        #[cfg_attr(feature = "serde", serde(rename = "c_is"))]
        pub c_is: f32,
        /// Mean motion difference
        #[cfg_attr(feature = "serde", serde(rename = "dn"))]
        pub dn: f64,
        /// Mean anomaly at reference time
        #[cfg_attr(feature = "serde", serde(rename = "m0"))]
        pub m0: f64,
        /// Eccentricity of satellite orbit
        #[cfg_attr(feature = "serde", serde(rename = "ecc"))]
        pub ecc: f64,
        /// Square root of the semi-major axis of orbit
        #[cfg_attr(feature = "serde", serde(rename = "sqrta"))]
        pub sqrta: f64,
        /// Longitude of ascending node of orbit plane at weekly epoch
        #[cfg_attr(feature = "serde", serde(rename = "omega0"))]
        pub omega0: f64,
        /// Rate of right ascension
        #[cfg_attr(feature = "serde", serde(rename = "omegadot"))]
        pub omegadot: f64,
        /// Argument of perigee
        #[cfg_attr(feature = "serde", serde(rename = "w"))]
        pub w: f64,
        /// Inclination
        #[cfg_attr(feature = "serde", serde(rename = "inc"))]
        pub inc: f64,
        /// Inclination first derivative
        #[cfg_attr(feature = "serde", serde(rename = "inc_dot"))]
        pub inc_dot: f64,
        /// Polynomial clock correction coefficient (clock bias)
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f32,
        /// Polynomial clock correction coefficient (clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f32,
        /// Polynomial clock correction coefficient (rate of clock drift)
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f32,
        /// Clock reference
        #[cfg_attr(feature = "serde", serde(rename = "toc"))]
        pub toc: GpsTimeSec,
        /// Issue of ephemeris data
        #[cfg_attr(feature = "serde", serde(rename = "iode"))]
        pub iode: u8,
        /// Issue of clock data
        #[cfg_attr(feature = "serde", serde(rename = "iodc"))]
        pub iodc: u16,
    }

    impl ConcreteMessage for MsgEphemerisQzss {
        const MESSAGE_TYPE: u16 = 142;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_QZSS";
    }

    impl SbpMessage for MsgEphemerisQzss {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisQzss {
        fn friendly_name() -> &'static str {
            "EPH QZSS"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisQzss {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisQzss(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisQzss {
        const MIN_LEN: usize = <EphemerisCommonContent as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.tgd)
                + WireFormat::len(&self.c_rs)
                + WireFormat::len(&self.c_rc)
                + WireFormat::len(&self.c_uc)
                + WireFormat::len(&self.c_us)
                + WireFormat::len(&self.c_ic)
                + WireFormat::len(&self.c_is)
                + WireFormat::len(&self.dn)
                + WireFormat::len(&self.m0)
                + WireFormat::len(&self.ecc)
                + WireFormat::len(&self.sqrta)
                + WireFormat::len(&self.omega0)
                + WireFormat::len(&self.omegadot)
                + WireFormat::len(&self.w)
                + WireFormat::len(&self.inc)
                + WireFormat::len(&self.inc_dot)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.toc)
                + WireFormat::len(&self.iode)
                + WireFormat::len(&self.iodc)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.c_rs, buf);
            WireFormat::write(&self.c_rc, buf);
            WireFormat::write(&self.c_uc, buf);
            WireFormat::write(&self.c_us, buf);
            WireFormat::write(&self.c_ic, buf);
            WireFormat::write(&self.c_is, buf);
            WireFormat::write(&self.dn, buf);
            WireFormat::write(&self.m0, buf);
            WireFormat::write(&self.ecc, buf);
            WireFormat::write(&self.sqrta, buf);
            WireFormat::write(&self.omega0, buf);
            WireFormat::write(&self.omegadot, buf);
            WireFormat::write(&self.w, buf);
            WireFormat::write(&self.inc, buf);
            WireFormat::write(&self.inc_dot, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.toc, buf);
            WireFormat::write(&self.iode, buf);
            WireFormat::write(&self.iodc, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisQzss {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                tgd: WireFormat::parse_unchecked(buf),
                c_rs: WireFormat::parse_unchecked(buf),
                c_rc: WireFormat::parse_unchecked(buf),
                c_uc: WireFormat::parse_unchecked(buf),
                c_us: WireFormat::parse_unchecked(buf),
                c_ic: WireFormat::parse_unchecked(buf),
                c_is: WireFormat::parse_unchecked(buf),
                dn: WireFormat::parse_unchecked(buf),
                m0: WireFormat::parse_unchecked(buf),
                ecc: WireFormat::parse_unchecked(buf),
                sqrta: WireFormat::parse_unchecked(buf),
                omega0: WireFormat::parse_unchecked(buf),
                omegadot: WireFormat::parse_unchecked(buf),
                w: WireFormat::parse_unchecked(buf),
                inc: WireFormat::parse_unchecked(buf),
                inc_dot: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                toc: WireFormat::parse_unchecked(buf),
                iode: WireFormat::parse_unchecked(buf),
                iodc: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_sbas {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;
    /// Satellite broadcast ephemeris for SBAS
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisSbas {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContent,
        /// Position of the GEO at time toe
        #[cfg_attr(feature = "serde", serde(rename = "pos"))]
        pub pos: [f64; 3],
        /// Velocity of the GEO at time toe
        #[cfg_attr(feature = "serde", serde(rename = "vel"))]
        pub vel: [f32; 3],
        /// Acceleration of the GEO at time toe
        #[cfg_attr(feature = "serde", serde(rename = "acc"))]
        pub acc: [f32; 3],
        /// Time offset of the GEO clock w.r.t. SBAS Network Time
        #[cfg_attr(feature = "serde", serde(rename = "a_gf0"))]
        pub a_gf0: f32,
        /// Drift of the GEO clock w.r.t. SBAS Network Time
        #[cfg_attr(feature = "serde", serde(rename = "a_gf1"))]
        pub a_gf1: f32,
    }

    impl ConcreteMessage for MsgEphemerisSbas {
        const MESSAGE_TYPE: u16 = 140;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_SBAS";
    }

    impl SbpMessage for MsgEphemerisSbas {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisSbas {
        fn friendly_name() -> &'static str {
            "EPH SBAS"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisSbas {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisSbas(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisSbas {
        const MIN_LEN: usize = <EphemerisCommonContent as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f32; 3] as WireFormat>::MIN_LEN
            + <[f32; 3] as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.pos)
                + WireFormat::len(&self.vel)
                + WireFormat::len(&self.acc)
                + WireFormat::len(&self.a_gf0)
                + WireFormat::len(&self.a_gf1)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.pos, buf);
            WireFormat::write(&self.vel, buf);
            WireFormat::write(&self.acc, buf);
            WireFormat::write(&self.a_gf0, buf);
            WireFormat::write(&self.a_gf1, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisSbas {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                pos: WireFormat::parse_unchecked(buf),
                vel: WireFormat::parse_unchecked(buf),
                acc: WireFormat::parse_unchecked(buf),
                a_gf0: WireFormat::parse_unchecked(buf),
                a_gf1: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_sbas_dep_a {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisSbasDepA {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContentDepA,
        /// Position of the GEO at time toe
        #[cfg_attr(feature = "serde", serde(rename = "pos"))]
        pub pos: [f64; 3],
        /// Velocity of the GEO at time toe
        #[cfg_attr(feature = "serde", serde(rename = "vel"))]
        pub vel: [f64; 3],
        /// Acceleration of the GEO at time toe
        #[cfg_attr(feature = "serde", serde(rename = "acc"))]
        pub acc: [f64; 3],
        /// Time offset of the GEO clock w.r.t. SBAS Network Time
        #[cfg_attr(feature = "serde", serde(rename = "a_gf0"))]
        pub a_gf0: f64,
        /// Drift of the GEO clock w.r.t. SBAS Network Time
        #[cfg_attr(feature = "serde", serde(rename = "a_gf1"))]
        pub a_gf1: f64,
    }

    impl ConcreteMessage for MsgEphemerisSbasDepA {
        const MESSAGE_TYPE: u16 = 130;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_SBAS_DEP_A";
    }

    impl SbpMessage for MsgEphemerisSbasDepA {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisSbasDepA {
        fn friendly_name() -> &'static str {
            "EPH SBAS DEP A"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisSbasDepA {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisSbasDepA(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisSbasDepA {
        const MIN_LEN: usize = <EphemerisCommonContentDepA as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.pos)
                + WireFormat::len(&self.vel)
                + WireFormat::len(&self.acc)
                + WireFormat::len(&self.a_gf0)
                + WireFormat::len(&self.a_gf1)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.pos, buf);
            WireFormat::write(&self.vel, buf);
            WireFormat::write(&self.acc, buf);
            WireFormat::write(&self.a_gf0, buf);
            WireFormat::write(&self.a_gf1, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisSbasDepA {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                pos: WireFormat::parse_unchecked(buf),
                vel: WireFormat::parse_unchecked(buf),
                acc: WireFormat::parse_unchecked(buf),
                a_gf0: WireFormat::parse_unchecked(buf),
                a_gf1: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_ephemeris_sbas_dep_b {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgEphemerisSbasDepB {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Values common for all ephemeris types
        #[cfg_attr(feature = "serde", serde(rename = "common"))]
        pub common: EphemerisCommonContentDepB,
        /// Position of the GEO at time toe
        #[cfg_attr(feature = "serde", serde(rename = "pos"))]
        pub pos: [f64; 3],
        /// Velocity of the GEO at time toe
        #[cfg_attr(feature = "serde", serde(rename = "vel"))]
        pub vel: [f64; 3],
        /// Acceleration of the GEO at time toe
        #[cfg_attr(feature = "serde", serde(rename = "acc"))]
        pub acc: [f64; 3],
        /// Time offset of the GEO clock w.r.t. SBAS Network Time
        #[cfg_attr(feature = "serde", serde(rename = "a_gf0"))]
        pub a_gf0: f64,
        /// Drift of the GEO clock w.r.t. SBAS Network Time
        #[cfg_attr(feature = "serde", serde(rename = "a_gf1"))]
        pub a_gf1: f64,
    }

    impl ConcreteMessage for MsgEphemerisSbasDepB {
        const MESSAGE_TYPE: u16 = 132;
        const MESSAGE_NAME: &'static str = "MSG_EPHEMERIS_SBAS_DEP_B";
    }

    impl SbpMessage for MsgEphemerisSbasDepB {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgEphemerisSbasDepB {
        fn friendly_name() -> &'static str {
            "EPH SBAS DEP B"
        }
    }

    impl TryFrom<Sbp> for MsgEphemerisSbasDepB {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgEphemerisSbasDepB(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgEphemerisSbasDepB {
        const MIN_LEN: usize = <EphemerisCommonContentDepB as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <[f64; 3] as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.common)
                + WireFormat::len(&self.pos)
                + WireFormat::len(&self.vel)
                + WireFormat::len(&self.acc)
                + WireFormat::len(&self.a_gf0)
                + WireFormat::len(&self.a_gf1)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.common, buf);
            WireFormat::write(&self.pos, buf);
            WireFormat::write(&self.vel, buf);
            WireFormat::write(&self.acc, buf);
            WireFormat::write(&self.a_gf0, buf);
            WireFormat::write(&self.a_gf1, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgEphemerisSbasDepB {
                sender_id: None,
                common: WireFormat::parse_unchecked(buf),
                pos: WireFormat::parse_unchecked(buf),
                vel: WireFormat::parse_unchecked(buf),
                acc: WireFormat::parse_unchecked(buf),
                a_gf0: WireFormat::parse_unchecked(buf),
                a_gf1: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_glo_biases {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// GLONASS L1/L2 Code-Phase biases
    ///
    /// The GLONASS L1/L2 Code-Phase biases allows to perform GPS+GLONASS integer
    /// ambiguity resolution for baselines with mixed receiver types (e.g.
    /// receiver of different manufacturers).
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgGloBiases {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// GLONASS FDMA signals mask
        #[cfg_attr(feature = "serde", serde(rename = "mask"))]
        pub mask: u8,
        /// GLONASS L1 C/A Code-Phase Bias
        #[cfg_attr(feature = "serde", serde(rename = "l1ca_bias"))]
        pub l1ca_bias: i16,
        /// GLONASS L1 P Code-Phase Bias
        #[cfg_attr(feature = "serde", serde(rename = "l1p_bias"))]
        pub l1p_bias: i16,
        /// GLONASS L2 C/A Code-Phase Bias
        #[cfg_attr(feature = "serde", serde(rename = "l2ca_bias"))]
        pub l2ca_bias: i16,
        /// GLONASS L2 P Code-Phase Bias
        #[cfg_attr(feature = "serde", serde(rename = "l2p_bias"))]
        pub l2p_bias: i16,
    }

    impl ConcreteMessage for MsgGloBiases {
        const MESSAGE_TYPE: u16 = 117;
        const MESSAGE_NAME: &'static str = "MSG_GLO_BIASES";
    }

    impl SbpMessage for MsgGloBiases {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgGloBiases {
        fn friendly_name() -> &'static str {
            "GLO BIASES"
        }
    }

    impl TryFrom<Sbp> for MsgGloBiases {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgGloBiases(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgGloBiases {
        const MIN_LEN: usize = <u8 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.mask)
                + WireFormat::len(&self.l1ca_bias)
                + WireFormat::len(&self.l1p_bias)
                + WireFormat::len(&self.l2ca_bias)
                + WireFormat::len(&self.l2p_bias)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.mask, buf);
            WireFormat::write(&self.l1ca_bias, buf);
            WireFormat::write(&self.l1p_bias, buf);
            WireFormat::write(&self.l2ca_bias, buf);
            WireFormat::write(&self.l2p_bias, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgGloBiases {
                sender_id: None,
                mask: WireFormat::parse_unchecked(buf),
                l1ca_bias: WireFormat::parse_unchecked(buf),
                l1p_bias: WireFormat::parse_unchecked(buf),
                l2ca_bias: WireFormat::parse_unchecked(buf),
                l2p_bias: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_gnss_capb {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// GNSS capabilities masks
    ///
    /// Bit masks of signal capabilities for each GNSS satellite PRN.
    /// Please see ICD-GPS-200 (Chapter 20.3.3.5.1.4) for more details.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgGnssCapb {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Navigation Message Correction Table Validity Time
        #[cfg_attr(feature = "serde", serde(rename = "t_nmct"))]
        pub t_nmct: GpsTimeSec,
        /// GNSS capabilities masks
        #[cfg_attr(feature = "serde", serde(rename = "gc"))]
        pub gc: GnssCapb,
    }

    impl ConcreteMessage for MsgGnssCapb {
        const MESSAGE_TYPE: u16 = 150;
        const MESSAGE_NAME: &'static str = "MSG_GNSS_CAPB";
    }

    impl SbpMessage for MsgGnssCapb {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgGnssCapb {
        fn friendly_name() -> &'static str {
            "GNSS CAPB"
        }
    }

    impl TryFrom<Sbp> for MsgGnssCapb {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgGnssCapb(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgGnssCapb {
        const MIN_LEN: usize =
            <GpsTimeSec as WireFormat>::MIN_LEN + <GnssCapb as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.t_nmct) + WireFormat::len(&self.gc)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.t_nmct, buf);
            WireFormat::write(&self.gc, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgGnssCapb {
                sender_id: None,
                t_nmct: WireFormat::parse_unchecked(buf),
                gc: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_gps_cnav_mt30 {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// GPS CNAV message type 30 (clock, ionosphere and group delay)
    ///
    /// The decoded content of one GPS civil navigation (CNAV) message of type 30
    /// (clock, ionosphere and group delay), broadcast on L2C (IS-GPS-200N Figure
    /// 30-3) or on L5 (IS-GPS-705J Figure 20-3). This message is for GPS
    /// satellites only. A decoder sends one message for each type 30 message that
    /// it receives, with no data from other message types. MSG_GROUP_DELAY
    /// carries T_GD, ISC_L1CA and ISC_L2C of the same message type in broadcast
    /// units; this message carries the full content of the message type. Each
    /// value is the broadcast value multiplied by the scale factor of the ICD,
    /// with no loss of resolution: each float field holds a broadcast value of at
    /// most 24 significant bits, which a float keeps exactly. The SV clock
    /// correction uses the algorithm of IS-GPS-200N 20.3.3.3.3.1 with the
    /// parameters of 30.3.3.2 (Table 30-III). The group delay parameters are
    /// those of IS-GPS-200N 30.3.3.3.1.1 (Table 30-IV) and IS-GPS-705J
    /// 20.3.3.3.1.2 (Table 20-IV), with the sign as broadcast: a single-frequency
    /// user of signal x corrects the SV code phase offset t_SV by subtracting
    /// T_GD and adding ISC_x (IS-GPS-200N 30.3.3.3.1.1.1, IS-GPS-705J
    /// 20.3.3.3.1.2.1). The ionospheric parameters are those of the single-
    /// frequency model of IS-GPS-200N 20.3.3.5.2.5, with the scale factors of
    /// Table 20-X (30.3.3.3.1.2).
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgGpsCnavMt30 {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Satellite PRN and the signal that carried the message, for example GPS
        /// L2CM or GPS L5I
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignal,
        /// Transmission time of the start of this message, in GPS time. The message
        /// TOW count times 6 s gives the start of the next message (IS-GPS-200N
        /// 30.3.3, IS-GPS-705J 20.3.3), thus t_msg is the TOW count times 6 s,
        /// minus 12 s on L2C (CM) and minus 6 s on L5. Message type 30 has no full
        /// week number, thus the week comes from the time of reception; a result
        /// before the start of the week is in the previous week.
        #[cfg_attr(feature = "serde", serde(rename = "t_msg"))]
        pub t_msg: GpsTimeSec,
        /// Status flags of the message
        #[cfg_attr(feature = "serde", serde(rename = "flags"))]
        pub flags: u8,
        /// CEI data sequence propagation time (IS-GPS-200N 30.3.3.2.1.2). The week
        /// is the broadcast 8-bit week number WN_OP (30.3.3.3.1.3) extended to a
        /// full week number: the latest week, not after the week of t_msg, with
        /// these 8 LSBs. A top after t_msg shows that the broadcast data are not
        /// consistent.
        #[cfg_attr(feature = "serde", serde(rename = "top"))]
        pub top: GpsTimeSec,
        /// Non-elevation-dependent accuracy index URA_NED0, -16 to 15 (IS-GPS-200N
        /// 30.3.3.2.4)
        #[cfg_attr(feature = "serde", serde(rename = "ura_ned0"))]
        pub ura_ned0: i8,
        /// Non-elevation-dependent accuracy change index URA_NED1, 0 to 7 (IS-
        /// GPS-200N 30.3.3.2.4)
        #[cfg_attr(feature = "serde", serde(rename = "ura_ned1"))]
        pub ura_ned1: u8,
        /// Non-elevation-dependent accuracy change rate index URA_NED2, 0 to 7 (IS-
        /// GPS-200N 30.3.3.2.4)
        #[cfg_attr(feature = "serde", serde(rename = "ura_ned2"))]
        pub ura_ned2: u8,
        /// Clock data reference time (IS-GPS-200N 30.3.3.2.1.1). The week puts toc
        /// within half a week of t_msg.
        #[cfg_attr(feature = "serde", serde(rename = "toc"))]
        pub toc: GpsTimeSec,
        /// SV clock bias correction coefficient. This field is a double because the
        /// 26-bit broadcast value does not fit in a float.
        #[cfg_attr(feature = "serde", serde(rename = "af0"))]
        pub af0: f64,
        /// SV clock drift correction coefficient
        #[cfg_attr(feature = "serde", serde(rename = "af1"))]
        pub af1: f32,
        /// SV clock drift rate correction coefficient
        #[cfg_attr(feature = "serde", serde(rename = "af2"))]
        pub af2: f32,
        /// Group delay differential T_GD between L1 P(Y) and L2 P(Y)
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: f32,
        /// Inter-signal correction between L1 P(Y) and L1 C/A
        #[cfg_attr(feature = "serde", serde(rename = "isc_l1ca"))]
        pub isc_l1ca: f32,
        /// Inter-signal correction between L1 P(Y) and L2C
        #[cfg_attr(feature = "serde", serde(rename = "isc_l2c"))]
        pub isc_l2c: f32,
        /// Inter-signal correction between L1 P(Y) and L5 I5
        #[cfg_attr(feature = "serde", serde(rename = "isc_l5i5"))]
        pub isc_l5i5: f32,
        /// Inter-signal correction between L1 P(Y) and L5 Q5
        #[cfg_attr(feature = "serde", serde(rename = "isc_l5q5"))]
        pub isc_l5q5: f32,
        /// Validity of the group delay fields. A bit is 1 when the decoder decoded
        /// the field and the value is usable. IS-GPS-200N and IS-GPS-705J define no
        /// broadcast value that marks a group delay as not available, and a
        /// broadcast 0 is a valid value: block IIR-M satellites, which have no L5
        /// signal, broadcast 0 for ISC_L5I5 and ISC_L5Q5. Earlier revisions of
        /// these ICDs defined the bit string 1000000000000 as a group delay value
        /// that is not available. A decoder clears the bit of a field that holds
        /// this bit string. When a bit is 0, the field is 0.
        #[cfg_attr(feature = "serde", serde(rename = "gd_valid"))]
        pub gd_valid: u8,
        /// Ionospheric parameter alpha_0
        #[cfg_attr(feature = "serde", serde(rename = "alpha0"))]
        pub alpha0: f32,
        /// Ionospheric parameter alpha_1
        #[cfg_attr(feature = "serde", serde(rename = "alpha1"))]
        pub alpha1: f32,
        /// Ionospheric parameter alpha_2
        #[cfg_attr(feature = "serde", serde(rename = "alpha2"))]
        pub alpha2: f32,
        /// Ionospheric parameter alpha_3
        #[cfg_attr(feature = "serde", serde(rename = "alpha3"))]
        pub alpha3: f32,
        /// Ionospheric parameter beta_0
        #[cfg_attr(feature = "serde", serde(rename = "beta0"))]
        pub beta0: f32,
        /// Ionospheric parameter beta_1
        #[cfg_attr(feature = "serde", serde(rename = "beta1"))]
        pub beta1: f32,
        /// Ionospheric parameter beta_2
        #[cfg_attr(feature = "serde", serde(rename = "beta2"))]
        pub beta2: f32,
        /// Ionospheric parameter beta_3
        #[cfg_attr(feature = "serde", serde(rename = "beta3"))]
        pub beta3: f32,
    }

    impl MsgGpsCnavMt30 {
        /// Gets the [AlertFlag][self::AlertFlag] stored in the `flags` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `AlertFlag` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `AlertFlag` were added.
        pub fn alert_flag(&self) -> Result<AlertFlag, u8> {
            get_bit_range!(self.flags, u8, u8, 0, 0).try_into()
        }

        /// Set the bitrange corresponding to the [AlertFlag][AlertFlag] of the `flags` bitfield.
        pub fn set_alert_flag(&mut self, alert_flag: AlertFlag) {
            set_bit_range!(&mut self.flags, alert_flag, u8, u8, 0, 0);
        }

        /// Gets the [IscL5Q5Valid][self::IscL5Q5Valid] stored in the `gd_valid` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `IscL5Q5Valid` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `IscL5Q5Valid` were added.
        pub fn isc_l5_q5_valid(&self) -> Result<IscL5Q5Valid, u8> {
            get_bit_range!(self.gd_valid, u8, u8, 4, 4).try_into()
        }

        /// Set the bitrange corresponding to the [IscL5Q5Valid][IscL5Q5Valid] of the `gd_valid` bitfield.
        pub fn set_isc_l5_q5_valid(&mut self, isc_l5_q5_valid: IscL5Q5Valid) {
            set_bit_range!(&mut self.gd_valid, isc_l5_q5_valid, u8, u8, 4, 4);
        }

        /// Gets the [IscL5I5Valid][self::IscL5I5Valid] stored in the `gd_valid` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `IscL5I5Valid` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `IscL5I5Valid` were added.
        pub fn isc_l5_i5_valid(&self) -> Result<IscL5I5Valid, u8> {
            get_bit_range!(self.gd_valid, u8, u8, 3, 3).try_into()
        }

        /// Set the bitrange corresponding to the [IscL5I5Valid][IscL5I5Valid] of the `gd_valid` bitfield.
        pub fn set_isc_l5_i5_valid(&mut self, isc_l5_i5_valid: IscL5I5Valid) {
            set_bit_range!(&mut self.gd_valid, isc_l5_i5_valid, u8, u8, 3, 3);
        }

        /// Gets the [IscL2CValid][self::IscL2CValid] stored in the `gd_valid` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `IscL2CValid` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `IscL2CValid` were added.
        pub fn isc_l2_c_valid(&self) -> Result<IscL2CValid, u8> {
            get_bit_range!(self.gd_valid, u8, u8, 2, 2).try_into()
        }

        /// Set the bitrange corresponding to the [IscL2CValid][IscL2CValid] of the `gd_valid` bitfield.
        pub fn set_isc_l2_c_valid(&mut self, isc_l2_c_valid: IscL2CValid) {
            set_bit_range!(&mut self.gd_valid, isc_l2_c_valid, u8, u8, 2, 2);
        }

        /// Gets the [IscL1CaValid][self::IscL1CaValid] stored in the `gd_valid` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `IscL1CaValid` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `IscL1CaValid` were added.
        pub fn isc_l1_ca_valid(&self) -> Result<IscL1CaValid, u8> {
            get_bit_range!(self.gd_valid, u8, u8, 1, 1).try_into()
        }

        /// Set the bitrange corresponding to the [IscL1CaValid][IscL1CaValid] of the `gd_valid` bitfield.
        pub fn set_isc_l1_ca_valid(&mut self, isc_l1_ca_valid: IscL1CaValid) {
            set_bit_range!(&mut self.gd_valid, isc_l1_ca_valid, u8, u8, 1, 1);
        }

        /// Gets the [TGdValid][self::TGdValid] stored in the `gd_valid` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `TGdValid` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `TGdValid` were added.
        pub fn t_gd_valid(&self) -> Result<TGdValid, u8> {
            get_bit_range!(self.gd_valid, u8, u8, 0, 0).try_into()
        }

        /// Set the bitrange corresponding to the [TGdValid][TGdValid] of the `gd_valid` bitfield.
        pub fn set_t_gd_valid(&mut self, t_gd_valid: TGdValid) {
            set_bit_range!(&mut self.gd_valid, t_gd_valid, u8, u8, 0, 0);
        }
    }

    impl ConcreteMessage for MsgGpsCnavMt30 {
        const MESSAGE_TYPE: u16 = 152;
        const MESSAGE_NAME: &'static str = "MSG_GPS_CNAV_MT30";
    }

    impl SbpMessage for MsgGpsCnavMt30 {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgGpsCnavMt30 {
        fn friendly_name() -> &'static str {
            "GPS CNAV MT30"
        }
    }

    impl TryFrom<Sbp> for MsgGpsCnavMt30 {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgGpsCnavMt30(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgGpsCnavMt30 {
        const MIN_LEN: usize = <GnssSignal as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <i8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <GpsTimeSec as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN
            + <f32 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.sid)
                + WireFormat::len(&self.t_msg)
                + WireFormat::len(&self.flags)
                + WireFormat::len(&self.top)
                + WireFormat::len(&self.ura_ned0)
                + WireFormat::len(&self.ura_ned1)
                + WireFormat::len(&self.ura_ned2)
                + WireFormat::len(&self.toc)
                + WireFormat::len(&self.af0)
                + WireFormat::len(&self.af1)
                + WireFormat::len(&self.af2)
                + WireFormat::len(&self.tgd)
                + WireFormat::len(&self.isc_l1ca)
                + WireFormat::len(&self.isc_l2c)
                + WireFormat::len(&self.isc_l5i5)
                + WireFormat::len(&self.isc_l5q5)
                + WireFormat::len(&self.gd_valid)
                + WireFormat::len(&self.alpha0)
                + WireFormat::len(&self.alpha1)
                + WireFormat::len(&self.alpha2)
                + WireFormat::len(&self.alpha3)
                + WireFormat::len(&self.beta0)
                + WireFormat::len(&self.beta1)
                + WireFormat::len(&self.beta2)
                + WireFormat::len(&self.beta3)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.t_msg, buf);
            WireFormat::write(&self.flags, buf);
            WireFormat::write(&self.top, buf);
            WireFormat::write(&self.ura_ned0, buf);
            WireFormat::write(&self.ura_ned1, buf);
            WireFormat::write(&self.ura_ned2, buf);
            WireFormat::write(&self.toc, buf);
            WireFormat::write(&self.af0, buf);
            WireFormat::write(&self.af1, buf);
            WireFormat::write(&self.af2, buf);
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.isc_l1ca, buf);
            WireFormat::write(&self.isc_l2c, buf);
            WireFormat::write(&self.isc_l5i5, buf);
            WireFormat::write(&self.isc_l5q5, buf);
            WireFormat::write(&self.gd_valid, buf);
            WireFormat::write(&self.alpha0, buf);
            WireFormat::write(&self.alpha1, buf);
            WireFormat::write(&self.alpha2, buf);
            WireFormat::write(&self.alpha3, buf);
            WireFormat::write(&self.beta0, buf);
            WireFormat::write(&self.beta1, buf);
            WireFormat::write(&self.beta2, buf);
            WireFormat::write(&self.beta3, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgGpsCnavMt30 {
                sender_id: None,
                sid: WireFormat::parse_unchecked(buf),
                t_msg: WireFormat::parse_unchecked(buf),
                flags: WireFormat::parse_unchecked(buf),
                top: WireFormat::parse_unchecked(buf),
                ura_ned0: WireFormat::parse_unchecked(buf),
                ura_ned1: WireFormat::parse_unchecked(buf),
                ura_ned2: WireFormat::parse_unchecked(buf),
                toc: WireFormat::parse_unchecked(buf),
                af0: WireFormat::parse_unchecked(buf),
                af1: WireFormat::parse_unchecked(buf),
                af2: WireFormat::parse_unchecked(buf),
                tgd: WireFormat::parse_unchecked(buf),
                isc_l1ca: WireFormat::parse_unchecked(buf),
                isc_l2c: WireFormat::parse_unchecked(buf),
                isc_l5i5: WireFormat::parse_unchecked(buf),
                isc_l5q5: WireFormat::parse_unchecked(buf),
                gd_valid: WireFormat::parse_unchecked(buf),
                alpha0: WireFormat::parse_unchecked(buf),
                alpha1: WireFormat::parse_unchecked(buf),
                alpha2: WireFormat::parse_unchecked(buf),
                alpha3: WireFormat::parse_unchecked(buf),
                beta0: WireFormat::parse_unchecked(buf),
                beta1: WireFormat::parse_unchecked(buf),
                beta2: WireFormat::parse_unchecked(buf),
                beta3: WireFormat::parse_unchecked(buf),
            }
        }
    }

    /// Alert flag
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum AlertFlag {
        /// Not raised
        NotRaised = 0,

        /// Raised, URA may be worse than indicated
        RaisedUraMayBeWorseThanIndicated = 1,
    }

    impl std::fmt::Display for AlertFlag {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                AlertFlag::NotRaised => f.write_str("Not raised"),
                AlertFlag::RaisedUraMayBeWorseThanIndicated => {
                    f.write_str("Raised, URA may be worse than indicated")
                }
            }
        }
    }

    impl TryFrom<u8> for AlertFlag {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(AlertFlag::NotRaised),
                1 => Ok(AlertFlag::RaisedUraMayBeWorseThanIndicated),
                i => Err(i),
            }
        }
    }

    /// ISC_L5Q5 valid
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum IscL5Q5Valid {
        /// ISC_L5Q5 not valid
        IscL5Q5NotValid = 0,

        /// ISC_L5Q5 valid
        IscL5Q5Valid = 1,
    }

    impl std::fmt::Display for IscL5Q5Valid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                IscL5Q5Valid::IscL5Q5NotValid => f.write_str("ISC_L5Q5 not valid"),
                IscL5Q5Valid::IscL5Q5Valid => f.write_str("ISC_L5Q5 valid"),
            }
        }
    }

    impl TryFrom<u8> for IscL5Q5Valid {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(IscL5Q5Valid::IscL5Q5NotValid),
                1 => Ok(IscL5Q5Valid::IscL5Q5Valid),
                i => Err(i),
            }
        }
    }

    /// ISC_L5I5 valid
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum IscL5I5Valid {
        /// ISC_L5I5 not valid
        IscL5I5NotValid = 0,

        /// ISC_L5I5 valid
        IscL5I5Valid = 1,
    }

    impl std::fmt::Display for IscL5I5Valid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                IscL5I5Valid::IscL5I5NotValid => f.write_str("ISC_L5I5 not valid"),
                IscL5I5Valid::IscL5I5Valid => f.write_str("ISC_L5I5 valid"),
            }
        }
    }

    impl TryFrom<u8> for IscL5I5Valid {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(IscL5I5Valid::IscL5I5NotValid),
                1 => Ok(IscL5I5Valid::IscL5I5Valid),
                i => Err(i),
            }
        }
    }

    /// ISC_L2C valid
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum IscL2CValid {
        /// ISC_L2C not valid
        IscL2CNotValid = 0,

        /// ISC_L2C valid
        IscL2CValid = 1,
    }

    impl std::fmt::Display for IscL2CValid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                IscL2CValid::IscL2CNotValid => f.write_str("ISC_L2C not valid"),
                IscL2CValid::IscL2CValid => f.write_str("ISC_L2C valid"),
            }
        }
    }

    impl TryFrom<u8> for IscL2CValid {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(IscL2CValid::IscL2CNotValid),
                1 => Ok(IscL2CValid::IscL2CValid),
                i => Err(i),
            }
        }
    }

    /// ISC_L1CA valid
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum IscL1CaValid {
        /// ISC_L1CA not valid
        IscL1CaNotValid = 0,

        /// ISC_L1CA valid
        IscL1CaValid = 1,
    }

    impl std::fmt::Display for IscL1CaValid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                IscL1CaValid::IscL1CaNotValid => f.write_str("ISC_L1CA not valid"),
                IscL1CaValid::IscL1CaValid => f.write_str("ISC_L1CA valid"),
            }
        }
    }

    impl TryFrom<u8> for IscL1CaValid {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(IscL1CaValid::IscL1CaNotValid),
                1 => Ok(IscL1CaValid::IscL1CaValid),
                i => Err(i),
            }
        }
    }

    /// T_GD valid
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum TGdValid {
        /// T_GD not valid
        TGdNotValid = 0,

        /// T_GD valid
        TGdValid = 1,
    }

    impl std::fmt::Display for TGdValid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                TGdValid::TGdNotValid => f.write_str("T_GD not valid"),
                TGdValid::TGdValid => f.write_str("T_GD valid"),
            }
        }
    }

    impl TryFrom<u8> for TGdValid {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(TGdValid::TGdNotValid),
                1 => Ok(TGdValid::TGdValid),
                i => Err(i),
            }
        }
    }
}

pub mod msg_group_delay {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Group Delay
    ///
    /// Please see ICD-GPS-200 (30.3.3.3.1.1) for more details.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgGroupDelay {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Data Predict Time of Week
        #[cfg_attr(feature = "serde", serde(rename = "t_op"))]
        pub t_op: GpsTimeSec,
        /// GNSS signal identifier
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignal,
        /// bit-field indicating validity of the values, LSB indicating tgd validity
        /// etc. 1 = value is valid, 0 = value is not valid.
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: i16,
        #[cfg_attr(feature = "serde", serde(rename = "isc_l1ca"))]
        pub isc_l1ca: i16,
        #[cfg_attr(feature = "serde", serde(rename = "isc_l2c"))]
        pub isc_l2c: i16,
    }

    impl ConcreteMessage for MsgGroupDelay {
        const MESSAGE_TYPE: u16 = 148;
        const MESSAGE_NAME: &'static str = "MSG_GROUP_DELAY";
    }

    impl SbpMessage for MsgGroupDelay {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgGroupDelay {
        fn friendly_name() -> &'static str {
            "GROUP DELAY"
        }
    }

    impl TryFrom<Sbp> for MsgGroupDelay {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgGroupDelay(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgGroupDelay {
        const MIN_LEN: usize = <GpsTimeSec as WireFormat>::MIN_LEN
            + <GnssSignal as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.t_op)
                + WireFormat::len(&self.sid)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.tgd)
                + WireFormat::len(&self.isc_l1ca)
                + WireFormat::len(&self.isc_l2c)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.t_op, buf);
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.isc_l1ca, buf);
            WireFormat::write(&self.isc_l2c, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgGroupDelay {
                sender_id: None,
                t_op: WireFormat::parse_unchecked(buf),
                sid: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                tgd: WireFormat::parse_unchecked(buf),
                isc_l1ca: WireFormat::parse_unchecked(buf),
                isc_l2c: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_group_delay_dep_a {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgGroupDelayDepA {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Data Predict Time of Week
        #[cfg_attr(feature = "serde", serde(rename = "t_op"))]
        pub t_op: GpsTimeDep,
        /// Satellite number
        #[cfg_attr(feature = "serde", serde(rename = "prn"))]
        pub prn: u8,
        /// bit-field indicating validity of the values, LSB indicating tgd validity
        /// etc. 1 = value is valid, 0 = value is not valid.
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: i16,
        #[cfg_attr(feature = "serde", serde(rename = "isc_l1ca"))]
        pub isc_l1ca: i16,
        #[cfg_attr(feature = "serde", serde(rename = "isc_l2c"))]
        pub isc_l2c: i16,
    }

    impl ConcreteMessage for MsgGroupDelayDepA {
        const MESSAGE_TYPE: u16 = 146;
        const MESSAGE_NAME: &'static str = "MSG_GROUP_DELAY_DEP_A";
    }

    impl SbpMessage for MsgGroupDelayDepA {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgGroupDelayDepA {
        fn friendly_name() -> &'static str {
            "GROUP DELAY DEP A"
        }
    }

    impl TryFrom<Sbp> for MsgGroupDelayDepA {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgGroupDelayDepA(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgGroupDelayDepA {
        const MIN_LEN: usize = <GpsTimeDep as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.t_op)
                + WireFormat::len(&self.prn)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.tgd)
                + WireFormat::len(&self.isc_l1ca)
                + WireFormat::len(&self.isc_l2c)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.t_op, buf);
            WireFormat::write(&self.prn, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.isc_l1ca, buf);
            WireFormat::write(&self.isc_l2c, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgGroupDelayDepA {
                sender_id: None,
                t_op: WireFormat::parse_unchecked(buf),
                prn: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                tgd: WireFormat::parse_unchecked(buf),
                isc_l1ca: WireFormat::parse_unchecked(buf),
                isc_l2c: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_group_delay_dep_b {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgGroupDelayDepB {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Data Predict Time of Week
        #[cfg_attr(feature = "serde", serde(rename = "t_op"))]
        pub t_op: GpsTimeSec,
        /// GNSS signal identifier
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignalDep,
        /// bit-field indicating validity of the values, LSB indicating tgd validity
        /// etc. 1 = value is valid, 0 = value is not valid.
        #[cfg_attr(feature = "serde", serde(rename = "valid"))]
        pub valid: u8,
        #[cfg_attr(feature = "serde", serde(rename = "tgd"))]
        pub tgd: i16,
        #[cfg_attr(feature = "serde", serde(rename = "isc_l1ca"))]
        pub isc_l1ca: i16,
        #[cfg_attr(feature = "serde", serde(rename = "isc_l2c"))]
        pub isc_l2c: i16,
    }

    impl ConcreteMessage for MsgGroupDelayDepB {
        const MESSAGE_TYPE: u16 = 147;
        const MESSAGE_NAME: &'static str = "MSG_GROUP_DELAY_DEP_B";
    }

    impl SbpMessage for MsgGroupDelayDepB {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgGroupDelayDepB {
        fn friendly_name() -> &'static str {
            "GROUP DELAY DEP B"
        }
    }

    impl TryFrom<Sbp> for MsgGroupDelayDepB {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgGroupDelayDepB(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgGroupDelayDepB {
        const MIN_LEN: usize = <GpsTimeSec as WireFormat>::MIN_LEN
            + <GnssSignalDep as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN
            + <i16 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.t_op)
                + WireFormat::len(&self.sid)
                + WireFormat::len(&self.valid)
                + WireFormat::len(&self.tgd)
                + WireFormat::len(&self.isc_l1ca)
                + WireFormat::len(&self.isc_l2c)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.t_op, buf);
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.valid, buf);
            WireFormat::write(&self.tgd, buf);
            WireFormat::write(&self.isc_l1ca, buf);
            WireFormat::write(&self.isc_l2c, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgGroupDelayDepB {
                sender_id: None,
                t_op: WireFormat::parse_unchecked(buf),
                sid: WireFormat::parse_unchecked(buf),
                valid: WireFormat::parse_unchecked(buf),
                tgd: WireFormat::parse_unchecked(buf),
                isc_l1ca: WireFormat::parse_unchecked(buf),
                isc_l2c: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_iono {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Iono corrections
    ///
    /// The ionospheric parameters which allow the "L1 only" or "L2 only" user to
    /// utilize the ionospheric model for computation of the ionospheric delay.
    /// Please see ICD-GPS-200 (Chapter 20.3.3.5.1.7) for more details.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgIono {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Navigation Message Correction Table Validity Time
        #[cfg_attr(feature = "serde", serde(rename = "t_nmct"))]
        pub t_nmct: GpsTimeSec,
        #[cfg_attr(feature = "serde", serde(rename = "a0"))]
        pub a0: f64,
        #[cfg_attr(feature = "serde", serde(rename = "a1"))]
        pub a1: f64,
        #[cfg_attr(feature = "serde", serde(rename = "a2"))]
        pub a2: f64,
        #[cfg_attr(feature = "serde", serde(rename = "a3"))]
        pub a3: f64,
        #[cfg_attr(feature = "serde", serde(rename = "b0"))]
        pub b0: f64,
        #[cfg_attr(feature = "serde", serde(rename = "b1"))]
        pub b1: f64,
        #[cfg_attr(feature = "serde", serde(rename = "b2"))]
        pub b2: f64,
        #[cfg_attr(feature = "serde", serde(rename = "b3"))]
        pub b3: f64,
    }

    impl ConcreteMessage for MsgIono {
        const MESSAGE_TYPE: u16 = 144;
        const MESSAGE_NAME: &'static str = "MSG_IONO";
    }

    impl SbpMessage for MsgIono {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgIono {
        fn friendly_name() -> &'static str {
            "IONO"
        }
    }

    impl TryFrom<Sbp> for MsgIono {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgIono(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgIono {
        const MIN_LEN: usize = <GpsTimeSec as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN
            + <f64 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.t_nmct)
                + WireFormat::len(&self.a0)
                + WireFormat::len(&self.a1)
                + WireFormat::len(&self.a2)
                + WireFormat::len(&self.a3)
                + WireFormat::len(&self.b0)
                + WireFormat::len(&self.b1)
                + WireFormat::len(&self.b2)
                + WireFormat::len(&self.b3)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.t_nmct, buf);
            WireFormat::write(&self.a0, buf);
            WireFormat::write(&self.a1, buf);
            WireFormat::write(&self.a2, buf);
            WireFormat::write(&self.a3, buf);
            WireFormat::write(&self.b0, buf);
            WireFormat::write(&self.b1, buf);
            WireFormat::write(&self.b2, buf);
            WireFormat::write(&self.b3, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgIono {
                sender_id: None,
                t_nmct: WireFormat::parse_unchecked(buf),
                a0: WireFormat::parse_unchecked(buf),
                a1: WireFormat::parse_unchecked(buf),
                a2: WireFormat::parse_unchecked(buf),
                a3: WireFormat::parse_unchecked(buf),
                b0: WireFormat::parse_unchecked(buf),
                b1: WireFormat::parse_unchecked(buf),
                b2: WireFormat::parse_unchecked(buf),
                b3: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_obs {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// GPS satellite observations
    ///
    /// The GPS observations message reports all the raw pseudorange and carrier
    /// phase observations for the satellites being tracked by the device. Carrier
    /// phase observation here is represented as a 40-bit fixed point number with
    /// Q32.8 layout (i.e. 32-bits of whole cycles and 8-bits of fractional
    /// cycles). The observations are be interoperable with 3rd party receivers
    /// and conform with typical RTCMv3 GNSS observations.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgObs {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Header of a GPS observation message
        #[cfg_attr(feature = "serde", serde(rename = "header"))]
        pub header: ObservationHeader,
        /// Pseudorange and carrier phase observation for a satellite being tracked.
        #[cfg_attr(feature = "serde", serde(rename = "obs"))]
        pub obs: Vec<PackedObsContent>,
    }

    impl ConcreteMessage for MsgObs {
        const MESSAGE_TYPE: u16 = 74;
        const MESSAGE_NAME: &'static str = "MSG_OBS";
    }

    impl SbpMessage for MsgObs {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }

        #[cfg(feature = "swiftnav")]
        fn gps_time(&self) -> Option<std::result::Result<time::MessageTime, time::GpsTimeError>> {
            let tow_s = (self.header.t.tow as f64) / 1000.0;
            let wn: i16 = match self.header.t.wn.try_into() {
                Ok(wn) => wn,
                Err(e) => return Some(Err(e.into())),
            };
            let gps_time = match time::GpsTime::new(wn, tow_s) {
                Ok(gps_time) => gps_time,
                Err(e) => return Some(Err(e.into())),
            };
            Some(Ok(time::MessageTime::Base(gps_time.into())))
        }
    }

    impl FriendlyName for MsgObs {
        fn friendly_name() -> &'static str {
            "OBS"
        }
    }

    impl TryFrom<Sbp> for MsgObs {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgObs(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgObs {
        const MIN_LEN: usize = <ObservationHeader as WireFormat>::MIN_LEN
            + <Vec<PackedObsContent> as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.header) + WireFormat::len(&self.obs)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.header, buf);
            WireFormat::write(&self.obs, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgObs {
                sender_id: None,
                header: WireFormat::parse_unchecked(buf),
                obs: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_obs_dep_a {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgObsDepA {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Header of a GPS observation message
        #[cfg_attr(feature = "serde", serde(rename = "header"))]
        pub header: ObservationHeaderDep,
        /// Pseudorange and carrier phase observation for a satellite being tracked.
        #[cfg_attr(feature = "serde", serde(rename = "obs"))]
        pub obs: Vec<PackedObsContentDepA>,
    }

    impl ConcreteMessage for MsgObsDepA {
        const MESSAGE_TYPE: u16 = 69;
        const MESSAGE_NAME: &'static str = "MSG_OBS_DEP_A";
    }

    impl SbpMessage for MsgObsDepA {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }

        #[cfg(feature = "swiftnav")]
        fn gps_time(&self) -> Option<std::result::Result<time::MessageTime, time::GpsTimeError>> {
            let tow_s = (self.header.t.tow as f64) / 1000.0;
            let wn: i16 = match self.header.t.wn.try_into() {
                Ok(wn) => wn,
                Err(e) => return Some(Err(e.into())),
            };
            let gps_time = match time::GpsTime::new(wn, tow_s) {
                Ok(gps_time) => gps_time,
                Err(e) => return Some(Err(e.into())),
            };
            Some(Ok(time::MessageTime::Rover(gps_time.into())))
        }
    }

    impl FriendlyName for MsgObsDepA {
        fn friendly_name() -> &'static str {
            "OBS DEP A"
        }
    }

    impl TryFrom<Sbp> for MsgObsDepA {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgObsDepA(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgObsDepA {
        const MIN_LEN: usize = <ObservationHeaderDep as WireFormat>::MIN_LEN
            + <Vec<PackedObsContentDepA> as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.header) + WireFormat::len(&self.obs)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.header, buf);
            WireFormat::write(&self.obs, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgObsDepA {
                sender_id: None,
                header: WireFormat::parse_unchecked(buf),
                obs: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_obs_dep_b {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgObsDepB {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Header of a GPS observation message
        #[cfg_attr(feature = "serde", serde(rename = "header"))]
        pub header: ObservationHeaderDep,
        /// Pseudorange and carrier phase observation for a satellite being tracked.
        #[cfg_attr(feature = "serde", serde(rename = "obs"))]
        pub obs: Vec<PackedObsContentDepB>,
    }

    impl ConcreteMessage for MsgObsDepB {
        const MESSAGE_TYPE: u16 = 67;
        const MESSAGE_NAME: &'static str = "MSG_OBS_DEP_B";
    }

    impl SbpMessage for MsgObsDepB {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }

        #[cfg(feature = "swiftnav")]
        fn gps_time(&self) -> Option<std::result::Result<time::MessageTime, time::GpsTimeError>> {
            let tow_s = (self.header.t.tow as f64) / 1000.0;
            let wn: i16 = match self.header.t.wn.try_into() {
                Ok(wn) => wn,
                Err(e) => return Some(Err(e.into())),
            };
            let gps_time = match time::GpsTime::new(wn, tow_s) {
                Ok(gps_time) => gps_time,
                Err(e) => return Some(Err(e.into())),
            };
            Some(Ok(time::MessageTime::Rover(gps_time.into())))
        }
    }

    impl FriendlyName for MsgObsDepB {
        fn friendly_name() -> &'static str {
            "OBS DEP B"
        }
    }

    impl TryFrom<Sbp> for MsgObsDepB {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgObsDepB(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgObsDepB {
        const MIN_LEN: usize = <ObservationHeaderDep as WireFormat>::MIN_LEN
            + <Vec<PackedObsContentDepB> as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.header) + WireFormat::len(&self.obs)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.header, buf);
            WireFormat::write(&self.obs, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgObsDepB {
                sender_id: None,
                header: WireFormat::parse_unchecked(buf),
                obs: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_obs_dep_c {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgObsDepC {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Header of a GPS observation message
        #[cfg_attr(feature = "serde", serde(rename = "header"))]
        pub header: ObservationHeaderDep,
        /// Pseudorange and carrier phase observation for a satellite being tracked.
        #[cfg_attr(feature = "serde", serde(rename = "obs"))]
        pub obs: Vec<PackedObsContentDepC>,
    }

    impl ConcreteMessage for MsgObsDepC {
        const MESSAGE_TYPE: u16 = 73;
        const MESSAGE_NAME: &'static str = "MSG_OBS_DEP_C";
    }

    impl SbpMessage for MsgObsDepC {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }

        #[cfg(feature = "swiftnav")]
        fn gps_time(&self) -> Option<std::result::Result<time::MessageTime, time::GpsTimeError>> {
            let tow_s = (self.header.t.tow as f64) / 1000.0;
            let wn: i16 = match self.header.t.wn.try_into() {
                Ok(wn) => wn,
                Err(e) => return Some(Err(e.into())),
            };
            let gps_time = match time::GpsTime::new(wn, tow_s) {
                Ok(gps_time) => gps_time,
                Err(e) => return Some(Err(e.into())),
            };
            Some(Ok(time::MessageTime::Rover(gps_time.into())))
        }
    }

    impl FriendlyName for MsgObsDepC {
        fn friendly_name() -> &'static str {
            "OBS DEP C"
        }
    }

    impl TryFrom<Sbp> for MsgObsDepC {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgObsDepC(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgObsDepC {
        const MIN_LEN: usize = <ObservationHeaderDep as WireFormat>::MIN_LEN
            + <Vec<PackedObsContentDepC> as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.header) + WireFormat::len(&self.obs)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.header, buf);
            WireFormat::write(&self.obs, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgObsDepC {
                sender_id: None,
                header: WireFormat::parse_unchecked(buf),
                obs: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_osr {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// OSR corrections
    ///
    /// The OSR message contains network corrections in an observation-like
    /// format.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgOsr {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Header of a GPS observation message
        #[cfg_attr(feature = "serde", serde(rename = "header"))]
        pub header: ObservationHeader,
        /// Network correction for a satellite signal.
        #[cfg_attr(feature = "serde", serde(rename = "obs"))]
        pub obs: Vec<PackedOsrContent>,
    }

    impl ConcreteMessage for MsgOsr {
        const MESSAGE_TYPE: u16 = 1600;
        const MESSAGE_NAME: &'static str = "MSG_OSR";
    }

    impl SbpMessage for MsgOsr {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }

        #[cfg(feature = "swiftnav")]
        fn gps_time(&self) -> Option<std::result::Result<time::MessageTime, time::GpsTimeError>> {
            let tow_s = (self.header.t.tow as f64) / 1000.0;
            let wn: i16 = match self.header.t.wn.try_into() {
                Ok(wn) => wn,
                Err(e) => return Some(Err(e.into())),
            };
            let gps_time = match time::GpsTime::new(wn, tow_s) {
                Ok(gps_time) => gps_time,
                Err(e) => return Some(Err(e.into())),
            };
            Some(Ok(time::MessageTime::Base(gps_time.into())))
        }
    }

    impl FriendlyName for MsgOsr {
        fn friendly_name() -> &'static str {
            "OSR"
        }
    }

    impl TryFrom<Sbp> for MsgOsr {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgOsr(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgOsr {
        const MIN_LEN: usize = <ObservationHeader as WireFormat>::MIN_LEN
            + <Vec<PackedOsrContent> as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.header) + WireFormat::len(&self.obs)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.header, buf);
            WireFormat::write(&self.obs, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgOsr {
                sender_id: None,
                header: WireFormat::parse_unchecked(buf),
                obs: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_sv_az_el {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Satellite azimuths and elevations
    ///
    /// Azimuth and elevation angles of all the visible satellites that the device
    /// does have ephemeris or almanac for.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgSvAzEl {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Azimuth and elevation per satellite
        #[cfg_attr(feature = "serde", serde(rename = "azel"))]
        pub azel: Vec<SvAzEl>,
    }

    impl ConcreteMessage for MsgSvAzEl {
        const MESSAGE_TYPE: u16 = 151;
        const MESSAGE_NAME: &'static str = "MSG_SV_AZ_EL";
    }

    impl SbpMessage for MsgSvAzEl {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgSvAzEl {
        fn friendly_name() -> &'static str {
            "SV AZ EL"
        }
    }

    impl TryFrom<Sbp> for MsgSvAzEl {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgSvAzEl(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgSvAzEl {
        const MIN_LEN: usize = <Vec<SvAzEl> as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.azel)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.azel, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgSvAzEl {
                sender_id: None,
                azel: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod msg_sv_configuration_gps_dep {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct MsgSvConfigurationGpsDep {
        /// The message sender_id
        #[cfg_attr(feature = "serde", serde(skip_serializing, alias = "sender"))]
        pub sender_id: Option<u16>,
        /// Navigation Message Correction Table Validity Time
        #[cfg_attr(feature = "serde", serde(rename = "t_nmct"))]
        pub t_nmct: GpsTimeSec,
        /// L2C capability mask, SV32 bit being MSB, SV1 bit being LSB
        #[cfg_attr(feature = "serde", serde(rename = "l2c_mask"))]
        pub l2c_mask: u32,
    }

    impl ConcreteMessage for MsgSvConfigurationGpsDep {
        const MESSAGE_TYPE: u16 = 145;
        const MESSAGE_NAME: &'static str = "MSG_SV_CONFIGURATION_GPS_DEP";
    }

    impl SbpMessage for MsgSvConfigurationGpsDep {
        fn message_name(&self) -> &'static str {
            <Self as ConcreteMessage>::MESSAGE_NAME
        }
        fn message_type(&self) -> Option<u16> {
            Some(<Self as ConcreteMessage>::MESSAGE_TYPE)
        }
        fn sender_id(&self) -> Option<u16> {
            self.sender_id
        }
        fn set_sender_id(&mut self, new_id: u16) {
            self.sender_id = Some(new_id);
        }
        fn encoded_len(&self) -> usize {
            WireFormat::len(self) + crate::HEADER_LEN + crate::CRC_LEN
        }
        fn is_valid(&self) -> bool {
            true
        }
        fn into_valid_msg(self) -> Result<Self, crate::messages::invalid::Invalid> {
            Ok(self)
        }
    }

    impl FriendlyName for MsgSvConfigurationGpsDep {
        fn friendly_name() -> &'static str {
            "SV CONFIGURATION GPS DEP"
        }
    }

    impl TryFrom<Sbp> for MsgSvConfigurationGpsDep {
        type Error = TryFromSbpError;
        fn try_from(msg: Sbp) -> Result<Self, Self::Error> {
            match msg {
                Sbp::MsgSvConfigurationGpsDep(m) => Ok(m),
                _ => Err(TryFromSbpError(msg)),
            }
        }
    }

    impl WireFormat for MsgSvConfigurationGpsDep {
        const MIN_LEN: usize = <GpsTimeSec as WireFormat>::MIN_LEN + <u32 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.t_nmct) + WireFormat::len(&self.l2c_mask)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.t_nmct, buf);
            WireFormat::write(&self.l2c_mask, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            MsgSvConfigurationGpsDep {
                sender_id: None,
                t_nmct: WireFormat::parse_unchecked(buf),
                l2c_mask: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod observation_header {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Header for observation message
    ///
    /// Header of a GNSS observation message.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct ObservationHeader {
        /// GNSS time of this observation
        #[cfg_attr(feature = "serde", serde(rename = "t"))]
        pub t: GpsTime,
        /// Total number of observations. First nibble is the size of the sequence
        /// (n), second nibble is the zero-indexed counter (ith packet of n)
        #[cfg_attr(feature = "serde", serde(rename = "n_obs"))]
        pub n_obs: u8,
    }

    impl WireFormat for ObservationHeader {
        const MIN_LEN: usize = <GpsTime as WireFormat>::MIN_LEN + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.t) + WireFormat::len(&self.n_obs)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.t, buf);
            WireFormat::write(&self.n_obs, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            ObservationHeader {
                t: WireFormat::parse_unchecked(buf),
                n_obs: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod observation_header_dep {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Header for observation message
    ///
    /// Header of a GPS observation message.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct ObservationHeaderDep {
        /// GPS time of this observation
        #[cfg_attr(feature = "serde", serde(rename = "t"))]
        pub t: GpsTimeDep,
        /// Total number of observations. First nibble is the size of the sequence
        /// (n), second nibble is the zero-indexed counter (ith packet of n)
        #[cfg_attr(feature = "serde", serde(rename = "n_obs"))]
        pub n_obs: u8,
    }

    impl WireFormat for ObservationHeaderDep {
        const MIN_LEN: usize = <GpsTimeDep as WireFormat>::MIN_LEN + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.t) + WireFormat::len(&self.n_obs)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.t, buf);
            WireFormat::write(&self.n_obs, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            ObservationHeaderDep {
                t: WireFormat::parse_unchecked(buf),
                n_obs: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod packed_obs_content {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// GNSS observations for a particular satellite signal
    ///
    /// Pseudorange and carrier phase observation for a satellite being tracked.
    /// The observations are interoperable with 3rd party receivers and conform
    /// with typical RTCM 3.1 message GPS/GLO observations.
    ///
    /// Carrier phase observations are not guaranteed to be aligned to the RINEX 3
    /// or RTCM 3.3 MSM reference signal and no 1/4 cycle adjustments are
    /// currently performed.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct PackedObsContent {
        /// Pseudorange observation
        #[cfg_attr(feature = "serde", serde(rename = "P"))]
        pub p: u32,
        /// Carrier phase observation with typical sign convention.
        #[cfg_attr(feature = "serde", serde(rename = "L"))]
        pub l: CarrierPhase,
        /// Doppler observation with typical sign convention.
        #[cfg_attr(feature = "serde", serde(rename = "D"))]
        pub d: Doppler,
        /// Carrier-to-Noise density.  Zero implies invalid cn0.
        #[cfg_attr(feature = "serde", serde(rename = "cn0"))]
        pub cn0: u8,
        /// Lock timer. This value gives an indication of the time for which a
        /// signal has maintained continuous phase lock. Whenever a signal has lost
        /// and regained lock, this value is reset to zero. It is encoded according
        /// to DF402 from the RTCM 10403.2 Amendment 2 specification.  Valid values
        /// range from 0 to 15 and the most significant nibble is reserved for
        /// future use.
        #[cfg_attr(feature = "serde", serde(rename = "lock"))]
        pub lock: u8,
        /// Measurement status flags. A bit field of flags providing the status of
        /// this observation.  If this field is 0 it means only the Cn0 estimate for
        /// the signal is valid.
        #[cfg_attr(feature = "serde", serde(rename = "flags"))]
        pub flags: u8,
        /// GNSS signal identifier (16 bit)
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignal,
    }

    impl PackedObsContent {
        /// Gets the [RaimExclusion][self::RaimExclusion] stored in the `flags` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `RaimExclusion` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `RaimExclusion` were added.
        pub fn raim_exclusion(&self) -> Result<RaimExclusion, u8> {
            get_bit_range!(self.flags, u8, u8, 7, 7).try_into()
        }

        /// Set the bitrange corresponding to the [RaimExclusion][RaimExclusion] of the `flags` bitfield.
        pub fn set_raim_exclusion(&mut self, raim_exclusion: RaimExclusion) {
            set_bit_range!(&mut self.flags, raim_exclusion, u8, u8, 7, 7);
        }

        /// Gets the [DopplerValid][self::DopplerValid] stored in the `flags` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `DopplerValid` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `DopplerValid` were added.
        pub fn doppler_valid(&self) -> Result<DopplerValid, u8> {
            get_bit_range!(self.flags, u8, u8, 3, 3).try_into()
        }

        /// Set the bitrange corresponding to the [DopplerValid][DopplerValid] of the `flags` bitfield.
        pub fn set_doppler_valid(&mut self, doppler_valid: DopplerValid) {
            set_bit_range!(&mut self.flags, doppler_valid, u8, u8, 3, 3);
        }

        /// Gets the [HalfCycleAmbiguity][self::HalfCycleAmbiguity] stored in the `flags` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `HalfCycleAmbiguity` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `HalfCycleAmbiguity` were added.
        pub fn halfcycle_ambiguity(&self) -> Result<HalfCycleAmbiguity, u8> {
            get_bit_range!(self.flags, u8, u8, 2, 2).try_into()
        }

        /// Set the bitrange corresponding to the [HalfCycleAmbiguity][HalfCycleAmbiguity] of the `flags` bitfield.
        pub fn set_halfcycle_ambiguity(&mut self, halfcycle_ambiguity: HalfCycleAmbiguity) {
            set_bit_range!(&mut self.flags, halfcycle_ambiguity, u8, u8, 2, 2);
        }

        /// Gets the [CarrierPhaseValid][self::CarrierPhaseValid] stored in the `flags` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `CarrierPhaseValid` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `CarrierPhaseValid` were added.
        pub fn carrier_phase_valid(&self) -> Result<CarrierPhaseValid, u8> {
            get_bit_range!(self.flags, u8, u8, 1, 1).try_into()
        }

        /// Set the bitrange corresponding to the [CarrierPhaseValid][CarrierPhaseValid] of the `flags` bitfield.
        pub fn set_carrier_phase_valid(&mut self, carrier_phase_valid: CarrierPhaseValid) {
            set_bit_range!(&mut self.flags, carrier_phase_valid, u8, u8, 1, 1);
        }

        /// Gets the [PseudorangeValid][self::PseudorangeValid] stored in the `flags` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `PseudorangeValid` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `PseudorangeValid` were added.
        pub fn pseudorange_valid(&self) -> Result<PseudorangeValid, u8> {
            get_bit_range!(self.flags, u8, u8, 0, 0).try_into()
        }

        /// Set the bitrange corresponding to the [PseudorangeValid][PseudorangeValid] of the `flags` bitfield.
        pub fn set_pseudorange_valid(&mut self, pseudorange_valid: PseudorangeValid) {
            set_bit_range!(&mut self.flags, pseudorange_valid, u8, u8, 0, 0);
        }
    }

    impl WireFormat for PackedObsContent {
        const MIN_LEN: usize = <u32 as WireFormat>::MIN_LEN
            + <CarrierPhase as WireFormat>::MIN_LEN
            + <Doppler as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <GnssSignal as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.p)
                + WireFormat::len(&self.l)
                + WireFormat::len(&self.d)
                + WireFormat::len(&self.cn0)
                + WireFormat::len(&self.lock)
                + WireFormat::len(&self.flags)
                + WireFormat::len(&self.sid)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.p, buf);
            WireFormat::write(&self.l, buf);
            WireFormat::write(&self.d, buf);
            WireFormat::write(&self.cn0, buf);
            WireFormat::write(&self.lock, buf);
            WireFormat::write(&self.flags, buf);
            WireFormat::write(&self.sid, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            PackedObsContent {
                p: WireFormat::parse_unchecked(buf),
                l: WireFormat::parse_unchecked(buf),
                d: WireFormat::parse_unchecked(buf),
                cn0: WireFormat::parse_unchecked(buf),
                lock: WireFormat::parse_unchecked(buf),
                flags: WireFormat::parse_unchecked(buf),
                sid: WireFormat::parse_unchecked(buf),
            }
        }
    }

    /// RAIM exclusion
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum RaimExclusion {
        /// No exclusion
        NoExclusion = 0,

        /// Measurement was excluded by SPP RAIM, use with care
        MeasurementWasExcludedBySppRaimUseWithCare = 1,
    }

    impl std::fmt::Display for RaimExclusion {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                RaimExclusion::NoExclusion => f.write_str("No exclusion"),
                RaimExclusion::MeasurementWasExcludedBySppRaimUseWithCare => {
                    f.write_str("Measurement was excluded by SPP RAIM, use with care")
                }
            }
        }
    }

    impl TryFrom<u8> for RaimExclusion {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(RaimExclusion::NoExclusion),
                1 => Ok(RaimExclusion::MeasurementWasExcludedBySppRaimUseWithCare),
                i => Err(i),
            }
        }
    }

    /// Doppler valid
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum DopplerValid {
        /// Invalid doppler measurement
        InvalidDopplerMeasurement = 0,

        /// Valid doppler measurement
        ValidDopplerMeasurement = 1,
    }

    impl std::fmt::Display for DopplerValid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                DopplerValid::InvalidDopplerMeasurement => {
                    f.write_str("Invalid doppler measurement")
                }
                DopplerValid::ValidDopplerMeasurement => f.write_str("Valid doppler measurement"),
            }
        }
    }

    impl TryFrom<u8> for DopplerValid {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(DopplerValid::InvalidDopplerMeasurement),
                1 => Ok(DopplerValid::ValidDopplerMeasurement),
                i => Err(i),
            }
        }
    }

    /// Half-cycle ambiguity
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum HalfCycleAmbiguity {
        /// Half cycle phase ambiguity unresolved
        HalfCyclePhaseAmbiguityUnresolved = 0,

        /// Half cycle phase ambiguity resolved
        HalfCyclePhaseAmbiguityResolved = 1,
    }

    impl std::fmt::Display for HalfCycleAmbiguity {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                HalfCycleAmbiguity::HalfCyclePhaseAmbiguityUnresolved => {
                    f.write_str("Half cycle phase ambiguity unresolved")
                }
                HalfCycleAmbiguity::HalfCyclePhaseAmbiguityResolved => {
                    f.write_str("Half cycle phase ambiguity resolved")
                }
            }
        }
    }

    impl TryFrom<u8> for HalfCycleAmbiguity {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(HalfCycleAmbiguity::HalfCyclePhaseAmbiguityUnresolved),
                1 => Ok(HalfCycleAmbiguity::HalfCyclePhaseAmbiguityResolved),
                i => Err(i),
            }
        }
    }

    /// Carrier phase valid
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum CarrierPhaseValid {
        /// Invalid carrier phase measurement
        InvalidCarrierPhaseMeasurement = 0,

        /// Valid carrier phase measurement
        ValidCarrierPhaseMeasurement = 1,
    }

    impl std::fmt::Display for CarrierPhaseValid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                CarrierPhaseValid::InvalidCarrierPhaseMeasurement => {
                    f.write_str("Invalid carrier phase measurement")
                }
                CarrierPhaseValid::ValidCarrierPhaseMeasurement => {
                    f.write_str("Valid carrier phase measurement")
                }
            }
        }
    }

    impl TryFrom<u8> for CarrierPhaseValid {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(CarrierPhaseValid::InvalidCarrierPhaseMeasurement),
                1 => Ok(CarrierPhaseValid::ValidCarrierPhaseMeasurement),
                i => Err(i),
            }
        }
    }

    /// Pseudorange valid
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum PseudorangeValid {
        /// Invalid pseudorange measurement
        InvalidPseudorangeMeasurement = 0,

        /// Valid pseudorange measurement and coarse TOW decoded
        ValidPseudorangeMeasurementAndCoarseTowDecoded = 1,
    }

    impl std::fmt::Display for PseudorangeValid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                PseudorangeValid::InvalidPseudorangeMeasurement => {
                    f.write_str("Invalid pseudorange measurement")
                }
                PseudorangeValid::ValidPseudorangeMeasurementAndCoarseTowDecoded => {
                    f.write_str("Valid pseudorange measurement and coarse TOW decoded")
                }
            }
        }
    }

    impl TryFrom<u8> for PseudorangeValid {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(PseudorangeValid::InvalidPseudorangeMeasurement),
                1 => Ok(PseudorangeValid::ValidPseudorangeMeasurementAndCoarseTowDecoded),
                i => Err(i),
            }
        }
    }
}

pub mod packed_obs_content_dep_a {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Deprecated
    ///
    /// Deprecated.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct PackedObsContentDepA {
        /// Pseudorange observation
        #[cfg_attr(feature = "serde", serde(rename = "P"))]
        pub p: u32,
        /// Carrier phase observation with opposite sign from typical convention
        #[cfg_attr(feature = "serde", serde(rename = "L"))]
        pub l: CarrierPhaseDepA,
        /// Carrier-to-Noise density
        #[cfg_attr(feature = "serde", serde(rename = "cn0"))]
        pub cn0: u8,
        /// Lock indicator. This value changes whenever a satellite signal has lost
        /// and regained lock, indicating that the carrier phase ambiguity may have
        /// changed.
        #[cfg_attr(feature = "serde", serde(rename = "lock"))]
        pub lock: u16,
        /// PRN-1 identifier of the satellite signal
        #[cfg_attr(feature = "serde", serde(rename = "prn"))]
        pub prn: u8,
    }

    impl WireFormat for PackedObsContentDepA {
        const MIN_LEN: usize = <u32 as WireFormat>::MIN_LEN
            + <CarrierPhaseDepA as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.p)
                + WireFormat::len(&self.l)
                + WireFormat::len(&self.cn0)
                + WireFormat::len(&self.lock)
                + WireFormat::len(&self.prn)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.p, buf);
            WireFormat::write(&self.l, buf);
            WireFormat::write(&self.cn0, buf);
            WireFormat::write(&self.lock, buf);
            WireFormat::write(&self.prn, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            PackedObsContentDepA {
                p: WireFormat::parse_unchecked(buf),
                l: WireFormat::parse_unchecked(buf),
                cn0: WireFormat::parse_unchecked(buf),
                lock: WireFormat::parse_unchecked(buf),
                prn: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod packed_obs_content_dep_b {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// GPS observations for a particular satellite signal
    ///
    /// Pseudorange and carrier phase observation for a satellite being tracked.
    /// Pseudoranges are referenced to a nominal pseudorange.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct PackedObsContentDepB {
        /// Pseudorange observation
        #[cfg_attr(feature = "serde", serde(rename = "P"))]
        pub p: u32,
        /// Carrier phase observation with opposite sign from typical convention.
        #[cfg_attr(feature = "serde", serde(rename = "L"))]
        pub l: CarrierPhaseDepA,
        /// Carrier-to-Noise density
        #[cfg_attr(feature = "serde", serde(rename = "cn0"))]
        pub cn0: u8,
        /// Lock indicator. This value changes whenever a satellite signal has lost
        /// and regained lock, indicating that the carrier phase ambiguity may have
        /// changed.
        #[cfg_attr(feature = "serde", serde(rename = "lock"))]
        pub lock: u16,
        /// GNSS signal identifier
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignalDep,
    }

    impl WireFormat for PackedObsContentDepB {
        const MIN_LEN: usize = <u32 as WireFormat>::MIN_LEN
            + <CarrierPhaseDepA as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <GnssSignalDep as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.p)
                + WireFormat::len(&self.l)
                + WireFormat::len(&self.cn0)
                + WireFormat::len(&self.lock)
                + WireFormat::len(&self.sid)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.p, buf);
            WireFormat::write(&self.l, buf);
            WireFormat::write(&self.cn0, buf);
            WireFormat::write(&self.lock, buf);
            WireFormat::write(&self.sid, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            PackedObsContentDepB {
                p: WireFormat::parse_unchecked(buf),
                l: WireFormat::parse_unchecked(buf),
                cn0: WireFormat::parse_unchecked(buf),
                lock: WireFormat::parse_unchecked(buf),
                sid: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod packed_obs_content_dep_c {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// GPS observations for a particular satellite signal
    ///
    /// Pseudorange and carrier phase observation for a satellite being tracked.
    /// The observations are be interoperable with 3rd party receivers and conform
    /// with typical RTCMv3 GNSS observations.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct PackedObsContentDepC {
        /// Pseudorange observation
        #[cfg_attr(feature = "serde", serde(rename = "P"))]
        pub p: u32,
        /// Carrier phase observation with typical sign convention.
        #[cfg_attr(feature = "serde", serde(rename = "L"))]
        pub l: CarrierPhase,
        /// Carrier-to-Noise density
        #[cfg_attr(feature = "serde", serde(rename = "cn0"))]
        pub cn0: u8,
        /// Lock indicator. This value changes whenever a satellite signal has lost
        /// and regained lock, indicating that the carrier phase ambiguity may have
        /// changed.
        #[cfg_attr(feature = "serde", serde(rename = "lock"))]
        pub lock: u16,
        /// GNSS signal identifier
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignalDep,
    }

    impl WireFormat for PackedObsContentDepC {
        const MIN_LEN: usize = <u32 as WireFormat>::MIN_LEN
            + <CarrierPhase as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <GnssSignalDep as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.p)
                + WireFormat::len(&self.l)
                + WireFormat::len(&self.cn0)
                + WireFormat::len(&self.lock)
                + WireFormat::len(&self.sid)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.p, buf);
            WireFormat::write(&self.l, buf);
            WireFormat::write(&self.cn0, buf);
            WireFormat::write(&self.lock, buf);
            WireFormat::write(&self.sid, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            PackedObsContentDepC {
                p: WireFormat::parse_unchecked(buf),
                l: WireFormat::parse_unchecked(buf),
                cn0: WireFormat::parse_unchecked(buf),
                lock: WireFormat::parse_unchecked(buf),
                sid: WireFormat::parse_unchecked(buf),
            }
        }
    }
}

pub mod packed_osr_content {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Network correction for a particular satellite signal
    ///
    /// Pseudorange and carrier phase network corrections for a satellite signal.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct PackedOsrContent {
        /// Pseudorange observation
        #[cfg_attr(feature = "serde", serde(rename = "P"))]
        pub p: u32,
        /// Carrier phase observation with typical sign convention.
        #[cfg_attr(feature = "serde", serde(rename = "L"))]
        pub l: CarrierPhase,
        /// Lock timer. This value gives an indication of the time for which a
        /// signal has maintained continuous phase lock. Whenever a signal has lost
        /// and regained lock, this value is reset to zero. It is encoded according
        /// to DF402 from the RTCM 10403.2 Amendment 2 specification.  Valid values
        /// range from 0 to 15 and the most significant nibble is reserved for
        /// future use.
        #[cfg_attr(feature = "serde", serde(rename = "lock"))]
        pub lock: u8,
        /// Correction flags.
        #[cfg_attr(feature = "serde", serde(rename = "flags"))]
        pub flags: u8,
        /// GNSS signal identifier (16 bit)
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignal,
        /// Slant ionospheric correction standard deviation
        #[cfg_attr(feature = "serde", serde(rename = "iono_std"))]
        pub iono_std: u16,
        /// Slant tropospheric correction standard deviation
        #[cfg_attr(feature = "serde", serde(rename = "tropo_std"))]
        pub tropo_std: u16,
        /// Orbit/clock/bias correction projected on range standard deviation
        #[cfg_attr(feature = "serde", serde(rename = "range_std"))]
        pub range_std: u16,
    }

    impl PackedOsrContent {
        /// Gets the [InvalidPhaseCorrections][self::InvalidPhaseCorrections] stored in the `flags` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `InvalidPhaseCorrections` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `InvalidPhaseCorrections` were added.
        pub fn invalid_phase_corrections(&self) -> Result<InvalidPhaseCorrections, u8> {
            get_bit_range!(self.flags, u8, u8, 4, 4).try_into()
        }

        /// Set the bitrange corresponding to the [InvalidPhaseCorrections][InvalidPhaseCorrections] of the `flags` bitfield.
        pub fn set_invalid_phase_corrections(
            &mut self,
            invalid_phase_corrections: InvalidPhaseCorrections,
        ) {
            set_bit_range!(&mut self.flags, invalid_phase_corrections, u8, u8, 4, 4);
        }

        /// Gets the [InvalidCodeCorrections][self::InvalidCodeCorrections] stored in the `flags` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `InvalidCodeCorrections` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `InvalidCodeCorrections` were added.
        pub fn invalid_code_corrections(&self) -> Result<InvalidCodeCorrections, u8> {
            get_bit_range!(self.flags, u8, u8, 3, 3).try_into()
        }

        /// Set the bitrange corresponding to the [InvalidCodeCorrections][InvalidCodeCorrections] of the `flags` bitfield.
        pub fn set_invalid_code_corrections(
            &mut self,
            invalid_code_corrections: InvalidCodeCorrections,
        ) {
            set_bit_range!(&mut self.flags, invalid_code_corrections, u8, u8, 3, 3);
        }

        /// Gets the [FullFixingFlag][self::FullFixingFlag] stored in the `flags` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `FullFixingFlag` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `FullFixingFlag` were added.
        pub fn full_fixing_flag(&self) -> Result<FullFixingFlag, u8> {
            get_bit_range!(self.flags, u8, u8, 2, 2).try_into()
        }

        /// Set the bitrange corresponding to the [FullFixingFlag][FullFixingFlag] of the `flags` bitfield.
        pub fn set_full_fixing_flag(&mut self, full_fixing_flag: FullFixingFlag) {
            set_bit_range!(&mut self.flags, full_fixing_flag, u8, u8, 2, 2);
        }

        /// Gets the [PartialFixingFlag][self::PartialFixingFlag] stored in the `flags` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `PartialFixingFlag` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `PartialFixingFlag` were added.
        pub fn partial_fixing_flag(&self) -> Result<PartialFixingFlag, u8> {
            get_bit_range!(self.flags, u8, u8, 1, 1).try_into()
        }

        /// Set the bitrange corresponding to the [PartialFixingFlag][PartialFixingFlag] of the `flags` bitfield.
        pub fn set_partial_fixing_flag(&mut self, partial_fixing_flag: PartialFixingFlag) {
            set_bit_range!(&mut self.flags, partial_fixing_flag, u8, u8, 1, 1);
        }

        /// Gets the [CorrectionValidity][self::CorrectionValidity] stored in the `flags` bitfield.
        ///
        /// Returns `Ok` if the bitrange contains a known `CorrectionValidity` variant.
        /// Otherwise the value of the bitrange is returned as an `Err(u8)`. This may be because of a malformed message,
        /// or because new variants of `CorrectionValidity` were added.
        pub fn correction_validity(&self) -> Result<CorrectionValidity, u8> {
            get_bit_range!(self.flags, u8, u8, 0, 0).try_into()
        }

        /// Set the bitrange corresponding to the [CorrectionValidity][CorrectionValidity] of the `flags` bitfield.
        pub fn set_correction_validity(&mut self, correction_validity: CorrectionValidity) {
            set_bit_range!(&mut self.flags, correction_validity, u8, u8, 0, 0);
        }
    }

    impl WireFormat for PackedOsrContent {
        const MIN_LEN: usize = <u32 as WireFormat>::MIN_LEN
            + <CarrierPhase as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <GnssSignal as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN
            + <u16 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.p)
                + WireFormat::len(&self.l)
                + WireFormat::len(&self.lock)
                + WireFormat::len(&self.flags)
                + WireFormat::len(&self.sid)
                + WireFormat::len(&self.iono_std)
                + WireFormat::len(&self.tropo_std)
                + WireFormat::len(&self.range_std)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.p, buf);
            WireFormat::write(&self.l, buf);
            WireFormat::write(&self.lock, buf);
            WireFormat::write(&self.flags, buf);
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.iono_std, buf);
            WireFormat::write(&self.tropo_std, buf);
            WireFormat::write(&self.range_std, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            PackedOsrContent {
                p: WireFormat::parse_unchecked(buf),
                l: WireFormat::parse_unchecked(buf),
                lock: WireFormat::parse_unchecked(buf),
                flags: WireFormat::parse_unchecked(buf),
                sid: WireFormat::parse_unchecked(buf),
                iono_std: WireFormat::parse_unchecked(buf),
                tropo_std: WireFormat::parse_unchecked(buf),
                range_std: WireFormat::parse_unchecked(buf),
            }
        }
    }

    /// Invalid phase corrections
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum InvalidPhaseCorrections {
        /// Valid phase corrections
        ValidPhaseCorrections = 0,

        /// Do not use phase corrections
        DoNotUsePhaseCorrections = 1,
    }

    impl std::fmt::Display for InvalidPhaseCorrections {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                InvalidPhaseCorrections::ValidPhaseCorrections => {
                    f.write_str("Valid phase corrections")
                }
                InvalidPhaseCorrections::DoNotUsePhaseCorrections => {
                    f.write_str("Do not use phase corrections")
                }
            }
        }
    }

    impl TryFrom<u8> for InvalidPhaseCorrections {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(InvalidPhaseCorrections::ValidPhaseCorrections),
                1 => Ok(InvalidPhaseCorrections::DoNotUsePhaseCorrections),
                i => Err(i),
            }
        }
    }

    /// Invalid code corrections
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum InvalidCodeCorrections {
        /// Valid code corrections
        ValidCodeCorrections = 0,

        /// Do not use code corrections
        DoNotUseCodeCorrections = 1,
    }

    impl std::fmt::Display for InvalidCodeCorrections {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                InvalidCodeCorrections::ValidCodeCorrections => {
                    f.write_str("Valid code corrections")
                }
                InvalidCodeCorrections::DoNotUseCodeCorrections => {
                    f.write_str("Do not use code corrections")
                }
            }
        }
    }

    impl TryFrom<u8> for InvalidCodeCorrections {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(InvalidCodeCorrections::ValidCodeCorrections),
                1 => Ok(InvalidCodeCorrections::DoNotUseCodeCorrections),
                i => Err(i),
            }
        }
    }

    /// Full fixing flag
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum FullFixingFlag {
        /// Full fixing unavailable
        FullFixingUnavailable = 0,

        /// Full fixing available
        FullFixingAvailable = 1,
    }

    impl std::fmt::Display for FullFixingFlag {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                FullFixingFlag::FullFixingUnavailable => f.write_str("Full fixing unavailable"),
                FullFixingFlag::FullFixingAvailable => f.write_str("Full fixing available"),
            }
        }
    }

    impl TryFrom<u8> for FullFixingFlag {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(FullFixingFlag::FullFixingUnavailable),
                1 => Ok(FullFixingFlag::FullFixingAvailable),
                i => Err(i),
            }
        }
    }

    /// Partial fixing flag
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum PartialFixingFlag {
        /// Partial fixing unavailable
        PartialFixingUnavailable = 0,

        /// Partial fixing available
        PartialFixingAvailable = 1,
    }

    impl std::fmt::Display for PartialFixingFlag {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                PartialFixingFlag::PartialFixingUnavailable => {
                    f.write_str("Partial fixing unavailable")
                }
                PartialFixingFlag::PartialFixingAvailable => {
                    f.write_str("Partial fixing available")
                }
            }
        }
    }

    impl TryFrom<u8> for PartialFixingFlag {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(PartialFixingFlag::PartialFixingUnavailable),
                1 => Ok(PartialFixingFlag::PartialFixingAvailable),
                i => Err(i),
            }
        }
    }

    /// Correction validity
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum CorrectionValidity {
        /// Do not use signal
        DoNotUseSignal = 0,

        /// Valid signal
        ValidSignal = 1,
    }

    impl std::fmt::Display for CorrectionValidity {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                CorrectionValidity::DoNotUseSignal => f.write_str("Do not use signal"),
                CorrectionValidity::ValidSignal => f.write_str("Valid signal"),
            }
        }
    }

    impl TryFrom<u8> for CorrectionValidity {
        type Error = u8;
        fn try_from(i: u8) -> Result<Self, u8> {
            match i {
                0 => Ok(CorrectionValidity::DoNotUseSignal),
                1 => Ok(CorrectionValidity::ValidSignal),
                i => Err(i),
            }
        }
    }
}

pub mod sv_az_el {
    #![allow(unused_imports)]

    use super::*;
    use crate::messages::gnss::*;
    use crate::messages::lib::*;

    /// Satellite azimuth and elevation
    ///
    /// Satellite azimuth and elevation.
    ///
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[allow(clippy::derive_partial_eq_without_eq)]
    #[derive(Debug, PartialEq, Clone)]
    pub struct SvAzEl {
        /// GNSS signal identifier
        #[cfg_attr(feature = "serde", serde(rename = "sid"))]
        pub sid: GnssSignal,
        /// Azimuth angle (range 0..179)
        #[cfg_attr(feature = "serde", serde(rename = "az"))]
        pub az: u8,
        /// Elevation angle (range -90..90)
        #[cfg_attr(feature = "serde", serde(rename = "el"))]
        pub el: i8,
    }

    impl WireFormat for SvAzEl {
        const MIN_LEN: usize = <GnssSignal as WireFormat>::MIN_LEN
            + <u8 as WireFormat>::MIN_LEN
            + <i8 as WireFormat>::MIN_LEN;
        fn len(&self) -> usize {
            WireFormat::len(&self.sid) + WireFormat::len(&self.az) + WireFormat::len(&self.el)
        }
        fn write<B: BufMut>(&self, buf: &mut B) {
            WireFormat::write(&self.sid, buf);
            WireFormat::write(&self.az, buf);
            WireFormat::write(&self.el, buf);
        }
        fn parse_unchecked<B: Buf>(buf: &mut B) -> Self {
            SvAzEl {
                sid: WireFormat::parse_unchecked(buf),
                az: WireFormat::parse_unchecked(buf),
                el: WireFormat::parse_unchecked(buf),
            }
        }
    }
}
