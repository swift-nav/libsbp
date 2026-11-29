#!/usr/bin/perl -w
#
# Copyright (C) 2015-2023 Swift Navigation Inc.
# Contact: https://support.swiftnav.com
#
# This source is subject to the license found in the file 'LICENSE' which must
# be distributed together with this source. All other rights reserved.
#
# THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
# EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
# WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.
#
# Test cases automatically generated from spec/tests/yaml/swiftnav/sbp/observation/test_MsgGPSCnavMt30.yaml
# with generate.py.  Do not modify by hand!

use strict;

BEGIN {
    # add grandparent directory to include path
    use Cwd qw(realpath);
    use File::Basename;
    unshift @INC, realpath(dirname($0))."/../../";
}

use KaitaiSbp::Sbp;
use KaitaiSbp::ParseUtils;
use IO::KaitaiStruct;
use Test::More;
use JSON::PP;
use MIME::Base64;
sub test_auto_check_sbp_observation_msg_gps_cnav_mt30_1() {
    my $buf = decode_base64("VZgAgPBdGQnmZwMAjgkAsD0DAI4J/QEC8HUDAI4JAAAAsGtiQD8AIMWsAAAAAACAR7IAAFgwAAADsgAAG7IAgBSyHwAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDHwR4=");
    my $stream = IO::KaitaiStruct::Stream->new($buf);
    my $msg = ParseUtils::get_flattened_msg(Sbp::SbpMessage->new($stream));
    
    is($msg->{'crc'}, 0x1EC1, "crc");
    
    is($msg->{'length'}, 93, "length");
    
    is($msg->{'msg_type'}, 0x98, "msg_type");
    
    is($msg->{'payload'}, "GQnmZwMAjgkAsD0DAI4J/QEC8HUDAI4JAAAAsGtiQD8AIMWsAAAAAACAR7IAAFgwAAADsgAAG7IAgBSyHwAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDH", "payload");
    
    is($msg->{'preamble'}, 0x55, "preamble");
    
    is($msg->{'sender'}, 0xF080, "sender");

    my $json = JSON::PP->new->convert_blessed->canonical;
    
    is($msg->af0(), 0.0005000139062758535, "af0");
    
    is($msg->af1(), -5.60262947146839e-12, "af1");
    
    is($msg->af2(), 0.0, "af2");
    
    is($msg->alpha0(), 1.1175870895385742e-08, "alpha0");
    
    is($msg->alpha1(), 7.450580596923828e-09, "alpha1");
    
    is($msg->alpha2(), -5.960464477539063e-08, "alpha2");
    
    is($msg->alpha3(), -1.1920928955078125e-07, "alpha3");
    
    is($msg->beta0(), 90112.0, "beta0");
    
    is($msg->beta1(), 16384.0, "beta1");
    
    is($msg->beta2(), -196608.0, "beta2");
    
    is($msg->beta3(), -65536.0, "beta3");
    
    is($msg->flags(), 0, "flags");
    
    is($msg->gd_valid(), 31, "gd_valid");
    
    is($msg->isc_l1ca(), 7.8580342233181e-10, "isc_l1ca");
    
    is($msg->isc_l2c(), -7.62520357966423e-09, "isc_l2c");
    
    is($msg->isc_l5i5(), -9.022187441587448e-09, "isc_l5i5");
    
    is($msg->isc_l5q5(), -8.64383764564991e-09, "isc_l5q5");
    
    is($json->encode($msg->sid()), $json->encode($json->decode(q{{"code":9,"sat":25}})), "sid");
    
    is($json->encode($msg->t_msg()), $json->encode($json->decode(q{{"tow":223206,"wn":2446}})), "t_msg");
    
    is($msg->tgd(), -1.1612428352236748e-08, "tgd");
    
    is($json->encode($msg->toc()), $json->encode($json->decode(q{{"tow":226800,"wn":2446}})), "toc");
    
    is($json->encode($msg->top()), $json->encode($json->decode(q{{"tow":212400,"wn":2446}})), "top");
    
    is($msg->ura_ned0(), -3, "ura_ned0");
    
    is($msg->ura_ned1(), 1, "ura_ned1");
    
    is($msg->ura_ned2(), 2, "ura_ned2");

    is($json->encode($msg), $json->encode($json->decode(q{{"af0":0.0005000139062758535,"af1":-5.60262947146839e-12,"af2":0.0,"alpha0":1.1175870895385742e-08,"alpha1":7.450580596923828e-09,"alpha2":-5.960464477539063e-08,"alpha3":-1.1920928955078125e-07,"beta0":90112.0,"beta1":16384.0,"beta2":-196608.0,"beta3":-65536.0,"crc":7873,"flags":0,"gd_valid":31,"isc_l1ca":7.8580342233181e-10,"isc_l2c":-7.62520357966423e-09,"isc_l5i5":-9.022187441587448e-09,"isc_l5q5":-8.64383764564991e-09,"length":93,"msg_type":152,"payload":"GQnmZwMAjgkAsD0DAI4J/QEC8HUDAI4JAAAAsGtiQD8AIMWsAAAAAACAR7IAAFgwAAADsgAAG7IAgBSyHwAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDH","preamble":85,"sender":61568,"sid":{"code":9,"sat":25},"t_msg":{"tow":223206,"wn":2446},"tgd":-1.1612428352236748e-08,"toc":{"tow":226800,"wn":2446},"top":{"tow":212400,"wn":2446},"ura_ned0":-3,"ura_ned1":1,"ura_ned2":2}})), "raw_json");
}
sub test_auto_check_sbp_observation_msg_gps_cnav_mt30_2() {
    my $buf = decode_base64("VZgAgPBdBQHsZwMAjgkAsD0DAI4J/gAD8HUDAI4JAAAAwF/YIL8AQF8sAAAAAAAAg7EAABCwAADNsQAAAAAAAAAAHwAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDH9W0=");
    my $stream = IO::KaitaiStruct::Stream->new($buf);
    my $msg = ParseUtils::get_flattened_msg(Sbp::SbpMessage->new($stream));
    
    is($msg->{'crc'}, 0x6DF5, "crc");
    
    is($msg->{'length'}, 93, "length");
    
    is($msg->{'msg_type'}, 0x98, "msg_type");
    
    is($msg->{'payload'}, "BQHsZwMAjgkAsD0DAI4J/gAD8HUDAI4JAAAAwF/YIL8AQF8sAAAAAAAAg7EAABCwAADNsQAAAAAAAAAAHwAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDH", "payload");
    
    is($msg->{'preamble'}, 0x55, "preamble");
    
    is($msg->{'sender'}, 0xF080, "sender");

    my $json = JSON::PP->new->convert_blessed->canonical;
    
    is($msg->af0(), -0.00012851876090280712, "af0");
    
    is($msg->af1(), 3.1725733151688473e-12, "af1");
    
    is($msg->af2(), 0.0, "af2");
    
    is($msg->alpha0(), 1.1175870895385742e-08, "alpha0");
    
    is($msg->alpha1(), 7.450580596923828e-09, "alpha1");
    
    is($msg->alpha2(), -5.960464477539063e-08, "alpha2");
    
    is($msg->alpha3(), -1.1920928955078125e-07, "alpha3");
    
    is($msg->beta0(), 90112.0, "beta0");
    
    is($msg->beta1(), 16384.0, "beta1");
    
    is($msg->beta2(), -196608.0, "beta2");
    
    is($msg->beta3(), -65536.0, "beta3");
    
    is($msg->flags(), 0, "flags");
    
    is($msg->gd_valid(), 31, "gd_valid");
    
    is($msg->isc_l1ca(), -5.238689482212067e-10, "isc_l1ca");
    
    is($msg->isc_l2c(), -5.966285243630409e-09, "isc_l2c");
    
    is($msg->isc_l5i5(), 0.0, "isc_l5i5");
    
    is($msg->isc_l5q5(), 0.0, "isc_l5q5");
    
    is($json->encode($msg->sid()), $json->encode($json->decode(q{{"code":1,"sat":5}})), "sid");
    
    is($json->encode($msg->t_msg()), $json->encode($json->decode(q{{"tow":223212,"wn":2446}})), "t_msg");
    
    is($msg->tgd(), -3.812601789832115e-09, "tgd");
    
    is($json->encode($msg->toc()), $json->encode($json->decode(q{{"tow":226800,"wn":2446}})), "toc");
    
    is($json->encode($msg->top()), $json->encode($json->decode(q{{"tow":212400,"wn":2446}})), "top");
    
    is($msg->ura_ned0(), -2, "ura_ned0");
    
    is($msg->ura_ned1(), 0, "ura_ned1");
    
    is($msg->ura_ned2(), 3, "ura_ned2");

    is($json->encode($msg), $json->encode($json->decode(q{{"af0":-0.00012851876090280712,"af1":3.1725733151688473e-12,"af2":0.0,"alpha0":1.1175870895385742e-08,"alpha1":7.450580596923828e-09,"alpha2":-5.960464477539063e-08,"alpha3":-1.1920928955078125e-07,"beta0":90112.0,"beta1":16384.0,"beta2":-196608.0,"beta3":-65536.0,"crc":28149,"flags":0,"gd_valid":31,"isc_l1ca":-5.238689482212067e-10,"isc_l2c":-5.966285243630409e-09,"isc_l5i5":0.0,"isc_l5q5":0.0,"length":93,"msg_type":152,"payload":"BQHsZwMAjgkAsD0DAI4J/gAD8HUDAI4JAAAAwF/YIL8AQF8sAAAAAAAAg7EAABCwAADNsQAAAAAAAAAAHwAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDH","preamble":85,"sender":61568,"sid":{"code":1,"sat":5},"t_msg":{"tow":223212,"wn":2446},"tgd":-3.812601789832115e-09,"toc":{"tow":226800,"wn":2446},"top":{"tow":212400,"wn":2446},"ura_ned0":-2,"ura_ned1":0,"ura_ned2":3}})), "raw_json");
}
sub test_auto_check_sbp_observation_msg_gps_cnav_mt30_3() {
    my $buf = decode_base64("VZgAgPBdDAH4ZwMAjgkAsD0DAI4J/AIB8HUDAI4JAAAAgFfMED8AAEmrAAAAAACADzIAAAAAAACeMQAAj7EAAJexHQAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDHsMQ=");
    my $stream = IO::KaitaiStruct::Stream->new($buf);
    my $msg = ParseUtils::get_flattened_msg(Sbp::SbpMessage->new($stream));
    
    is($msg->{'crc'}, 0xC4B0, "crc");
    
    is($msg->{'length'}, 93, "length");
    
    is($msg->{'msg_type'}, 0x98, "msg_type");
    
    is($msg->{'payload'}, "DAH4ZwMAjgkAsD0DAI4J/AIB8HUDAI4JAAAAgFfMED8AAEmrAAAAAACADzIAAAAAAACeMQAAj7EAAJexHQAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDH", "payload");
    
    is($msg->{'preamble'}, 0x55, "preamble");
    
    is($msg->{'sender'}, 0xF080, "sender");

    my $json = JSON::PP->new->convert_blessed->canonical;
    
    is($msg->af0(), 6.408008630387485e-05, "af0");
    
    is($msg->af1(), -7.140954494389007e-13, "af1");
    
    is($msg->af2(), 0.0, "af2");
    
    is($msg->alpha0(), 1.1175870895385742e-08, "alpha0");
    
    is($msg->alpha1(), 7.450580596923828e-09, "alpha1");
    
    is($msg->alpha2(), -5.960464477539063e-08, "alpha2");
    
    is($msg->alpha3(), -1.1920928955078125e-07, "alpha3");
    
    is($msg->beta0(), 90112.0, "beta0");
    
    is($msg->beta1(), 16384.0, "beta1");
    
    is($msg->beta2(), -196608.0, "beta2");
    
    is($msg->beta3(), -65536.0, "beta3");
    
    is($msg->flags(), 0, "flags");
    
    is($msg->gd_valid(), 29, "gd_valid");
    
    is($msg->isc_l1ca(), 0.0, "isc_l1ca");
    
    is($msg->isc_l2c(), 4.598405212163925e-09, "isc_l2c");
    
    is($msg->isc_l5i5(), -4.16184775531292e-09, "isc_l5i5");
    
    is($msg->isc_l5q5(), -4.394678398966789e-09, "isc_l5q5");
    
    is($json->encode($msg->sid()), $json->encode($json->decode(q{{"code":1,"sat":12}})), "sid");
    
    is($json->encode($msg->t_msg()), $json->encode($json->decode(q{{"tow":223224,"wn":2446}})), "t_msg");
    
    is($msg->tgd(), 8.352799341082573e-09, "tgd");
    
    is($json->encode($msg->toc()), $json->encode($json->decode(q{{"tow":226800,"wn":2446}})), "toc");
    
    is($json->encode($msg->top()), $json->encode($json->decode(q{{"tow":212400,"wn":2446}})), "top");
    
    is($msg->ura_ned0(), -4, "ura_ned0");
    
    is($msg->ura_ned1(), 2, "ura_ned1");
    
    is($msg->ura_ned2(), 1, "ura_ned2");

    is($json->encode($msg), $json->encode($json->decode(q{{"af0":6.408008630387485e-05,"af1":-7.140954494389007e-13,"af2":0.0,"alpha0":1.1175870895385742e-08,"alpha1":7.450580596923828e-09,"alpha2":-5.960464477539063e-08,"alpha3":-1.1920928955078125e-07,"beta0":90112.0,"beta1":16384.0,"beta2":-196608.0,"beta3":-65536.0,"crc":50352,"flags":0,"gd_valid":29,"isc_l1ca":0.0,"isc_l2c":4.598405212163925e-09,"isc_l5i5":-4.16184775531292e-09,"isc_l5q5":-4.394678398966789e-09,"length":93,"msg_type":152,"payload":"DAH4ZwMAjgkAsD0DAI4J/AIB8HUDAI4JAAAAgFfMED8AAEmrAAAAAACADzIAAAAAAACeMQAAj7EAAJexHQAAQDIAAAAyAACAswAAALQAALBHAACARgAAQMgAAIDH","preamble":85,"sender":61568,"sid":{"code":1,"sat":12},"t_msg":{"tow":223224,"wn":2446},"tgd":8.352799341082573e-09,"toc":{"tow":226800,"wn":2446},"top":{"tow":212400,"wn":2446},"ura_ned0":-4,"ura_ned1":2,"ura_ned2":1}})), "raw_json");
}
test_auto_check_sbp_observation_msg_gps_cnav_mt30_1();
test_auto_check_sbp_observation_msg_gps_cnav_mt30_2();
test_auto_check_sbp_observation_msg_gps_cnav_mt30_3();

done_testing();
