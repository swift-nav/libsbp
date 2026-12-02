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
# Test cases automatically generated from spec/tests/yaml/swiftnav/sbp/observation/test_MsgBdsBcnav2Mt30.yaml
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
sub test_auto_check_sbp_observation_msg_bds_bcnav2_mt30_1() {
    my $buf = decode_base64("VZoAgPBQHi/xZwMAjgkAAALuZwMAjgm9Nwa6AOwvLQAAAABpAQAAU7IAADSxAADKMQcAAM1BAAAYwAAAkEAAAEhAAADIwAAAoD8AAGC/AAAAPwAA0L89yg==");
    my $stream = IO::KaitaiStruct::Stream->new($buf);
    my $msg = ParseUtils::get_flattened_msg(Sbp::SbpMessage->new($stream));
    
    is($msg->{'crc'}, 0xCA3D, "crc");
    
    is($msg->{'length'}, 80, "length");
    
    is($msg->{'msg_type'}, 0x9A, "msg_type");
    
    is($msg->{'payload'}, "Hi/xZwMAjgkAAALuZwMAjgm9Nwa6AOwvLQAAAABpAQAAU7IAADSxAADKMQcAAM1BAAAYwAAAkEAAAEhAAADIwAAAoD8AAGC/AAAAPwAA0L8=", "payload");
    
    is($msg->{'preamble'}, 0x55, "preamble");
    
    is($msg->{'sender'}, 0xF080, "sender");

    my $json = JSON::PP->new->convert_blessed->canonical;
    
    is($msg->a0(), -0.0005119999987073243, "a0");
    
    is($msg->a1(), 1.000000082740371e-11, "a1");
    
    is($msg->a2(), 0.0, "a2");
    
    is($msg->alpha1(), 25.625, "alpha1");
    
    is($msg->alpha2(), -2.375, "alpha2");
    
    is($msg->alpha3(), 4.5, "alpha3");
    
    is($msg->alpha4(), 3.125, "alpha4");
    
    is($msg->alpha5(), -6.25, "alpha5");
    
    is($msg->alpha6(), 1.25, "alpha6");
    
    is($msg->alpha7(), -0.875, "alpha7");
    
    is($msg->alpha8(), 0.5, "alpha8");
    
    is($msg->alpha9(), -1.625, "alpha9");
    
    is($msg->gd_valid(), 7, "gd_valid");
    
    is($msg->health(), 0, "health");
    
    is($msg->integrity(), 0, "integrity");
    
    is($msg->iodc(), 361, "iodc");
    
    is($msg->isc_b2ad(), -2.6193447411060333e-09, "isc_b2ad");
    
    is($json->encode($msg->sid()), $json->encode($json->decode(q{{"code":47,"sat":30}})), "sid");
    
    is($msg->sismai(), 2, "sismai");
    
    is($json->encode($msg->t_msg()), $json->encode($json->decode(q{{"tow":223217,"wn":2446}})), "t_msg");
    
    is($msg->tgd_b1cp(), 5.878973752260208e-09, "tgd_b1cp");
    
    is($msg->tgd_b2ap(), -1.2281816452741623e-08, "tgd_b2ap");
    
    is($json->encode($msg->toc()), $json->encode($json->decode(q{{"tow":223214,"wn":2446}})), "toc");

    is($json->encode($msg), $json->encode($json->decode(q{{"a0":-0.0005119999987073243,"a1":1.000000082740371e-11,"a2":0.0,"alpha1":25.625,"alpha2":-2.375,"alpha3":4.5,"alpha4":3.125,"alpha5":-6.25,"alpha6":1.25,"alpha7":-0.875,"alpha8":0.5,"alpha9":-1.625,"crc":51773,"gd_valid":7,"health":0,"integrity":0,"iodc":361,"isc_b2ad":-2.6193447411060333e-09,"length":80,"msg_type":154,"payload":"Hi/xZwMAjgkAAALuZwMAjgm9Nwa6AOwvLQAAAABpAQAAU7IAADSxAADKMQcAAM1BAAAYwAAAkEAAAEhAAADIwAAAoD8AAGC/AAAAPwAA0L8=","preamble":85,"sender":61568,"sid":{"code":47,"sat":30},"sismai":2,"t_msg":{"tow":223217,"wn":2446},"tgd_b1cp":5.878973752260208e-09,"tgd_b2ap":-1.2281816452741623e-08,"toc":{"tow":223214,"wn":2446}}})), "raw_json");
}
test_auto_check_sbp_observation_msg_bds_bcnav2_mt30_1();

done_testing();
