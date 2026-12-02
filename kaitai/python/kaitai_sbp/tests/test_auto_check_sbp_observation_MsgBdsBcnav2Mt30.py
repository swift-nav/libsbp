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

import kaitai_sbp.sbp as sbp
from kaitai_sbp.parse_utils import get_flattened_msg
from kaitai_sbp.tests.utils import dictify
from kaitaistruct import KaitaiStream
import io
import base64

def test_auto_check_sbp_observation_msg_bds_bcnav2_mt30_1():
    buf = base64.standard_b64decode("VZoAgPBQHi/xZwMAjgkAAALuZwMAjgm9Nwa6AOwvLQAAAABpAQAAU7IAADSxAADKMQcAAM1BAAAYwAAAkEAAAEhAAADIwAAAoD8AAGC/AAAAPwAA0L89yg==")

    stream = KaitaiStream(io.BytesIO(buf))
    msg = get_flattened_msg(sbp.Sbp.SbpMessage(stream))
    
    assert msg.crc == 0xCA3D
    
    assert msg.length == 80
    
    assert msg.msg_type == 0x9A
    
    assert msg.payload == "Hi/xZwMAjgkAAALuZwMAjgm9Nwa6AOwvLQAAAABpAQAAU7IAADSxAADKMQcAAM1BAAAYwAAAkEAAAEhAAADIwAAAoD8AAGC/AAAAPwAA0L8="
    
    assert msg.preamble == 0x55
    
    assert msg.sender == 0xF080
    
    assert dictify(msg.a0) == -0.0005119999987073243
    
    assert dictify(msg.a1) == 1.000000082740371e-11
    
    assert dictify(msg.a2) == 0.0
    
    assert dictify(msg.alpha1) == 25.625
    
    assert dictify(msg.alpha2) == -2.375
    
    assert dictify(msg.alpha3) == 4.5
    
    assert dictify(msg.alpha4) == 3.125
    
    assert dictify(msg.alpha5) == -6.25
    
    assert dictify(msg.alpha6) == 1.25
    
    assert dictify(msg.alpha7) == -0.875
    
    assert dictify(msg.alpha8) == 0.5
    
    assert dictify(msg.alpha9) == -1.625
    
    assert dictify(msg.gd_valid) == 7
    
    assert dictify(msg.health) == 0
    
    assert dictify(msg.integrity) == 0
    
    assert dictify(msg.iodc) == 361
    
    assert dictify(msg.isc_b2ad) == -2.6193447411060333e-09
    
    assert dictify(msg.sid) == {'code': 47, 'sat': 30}
    
    assert dictify(msg.sismai) == 2
    
    assert dictify(msg.t_msg) == {'tow': 223217, 'wn': 2446}
    
    assert dictify(msg.tgd_b1cp) == 5.878973752260208e-09
    
    assert dictify(msg.tgd_b2ap) == -1.2281816452741623e-08
    
    assert dictify(msg.toc) == {'tow': 223214, 'wn': 2446}

    assert dictify(msg) == {'preamble': 85, 'msg_type': 154, 'sender': 61568, 'length': 80, 'payload': 'Hi/xZwMAjgkAAALuZwMAjgm9Nwa6AOwvLQAAAABpAQAAU7IAADSxAADKMQcAAM1BAAAYwAAAkEAAAEhAAADIwAAAoD8AAGC/AAAAPwAA0L8=', 'crc': 51773, 'sid': {'sat': 30, 'code': 47}, 't_msg': {'tow': 223217, 'wn': 2446}, 'health': 0, 'integrity': 0, 'sismai': 2, 'toc': {'tow': 223214, 'wn': 2446}, 'a0': -0.0005119999987073243, 'a1': 1.000000082740371e-11, 'a2': 0.0, 'iodc': 361, 'tgd_b2ap': -1.2281816452741623e-08, 'isc_b2ad': -2.6193447411060333e-09, 'tgd_b1cp': 5.878973752260208e-09, 'gd_valid': 7, 'alpha1': 25.625, 'alpha2': -2.375, 'alpha3': 4.5, 'alpha4': 3.125, 'alpha5': -6.25, 'alpha6': 1.25, 'alpha7': -0.875, 'alpha8': 0.5, 'alpha9': -1.625}
