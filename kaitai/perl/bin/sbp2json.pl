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

use strict;

BEGIN {
    # add parent directory to include path
    use Cwd qw(realpath);
    use File::Basename;
    unshift @INC, realpath(dirname($0))."/../";
}

use JSON::XS;
use KaitaiSbp::ParseUtils;


sub sbp2json($) {
    my $fd = shift || die;

    my $json = JSON::XS->new->convert_blessed;

    my $stream = BufferedKaitaiStream->new($fd, ParseUtils::SBP_MAX_FRAME_LEN);

    while(defined(my $msg = ParseUtils::next_message($stream))) {
        print $json->encode($msg), "\n";
    }
}

if(@ARGV) {
    foreach(@ARGV) {
        open(my $fh, '<', $_) || die "Cannot open '$_'";
        sbp2json($fh);
        close $fh;
    }
} else {
    sbp2json(\*STDIN);
}
