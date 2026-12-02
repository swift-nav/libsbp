#!/usr/bin/perl -w
#
# Copyright (C) 2015-2026 Swift Navigation Inc.
# Contact: https://support.swiftnav.com
#
# This source is subject to the license found in the file 'LICENSE' which must
# be distributed together with this source. All other rights reserved.
#
# THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
# EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
# WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.
#
# Framing tests for ParseUtils::next_message.
#
# A reader returns a frame only if it has the preamble, a complete header,
# payload and CRC, and a correct CRC. When a candidate frame fails, the search
# for the next preamble resumes at the byte after its preamble. At the end of
# the input, a candidate frame that is cut off fails in the same way.

use strict;

BEGIN {
    # add grandparent directory to include path
    use Cwd qw(realpath);
    use File::Basename;
    unshift @INC, realpath(dirname($0))."/../../";
}

use KaitaiSbp::ParseUtils;
use IO::KaitaiStruct;
use Test::More;
use MIME::Base64;


# a file handle whose reads return at most 7 bytes, like a slow pipe
package TrickleHandle;

sub TIEHANDLE {
    my ($class, $data) = @_;
    return bless { data => $data, pos => 0 }, $class;
}

sub READ {
    my $self = shift;
    my $bufref = \$_[0];
    my (undef, $len, $offset) = @_;
    $offset = 0 if(!defined($offset));
    my $chunk = substr($self->{data}, $self->{pos}, $len < 7 ? $len : 7);
    $self->{pos} += length($chunk);
    $$bufref = '' if(!defined($$bufref));
    substr($$bufref, $offset) = $chunk;
    return length($chunk);
}

sub EOF {
    my ($self) = @_;
    return $self->{pos} >= length($self->{data});
}


package main;

# a header that declares a 255-byte payload
my $STRAY_HEADER = "\x55\x01\x02\x03\x04\xff";

# 50 bytes, none of them a preamble
my $GARBAGE = join('', map { chr } 1 .. 50);

# message type and payload length of each frame: heartbeat, GPS time, LLH
# position, NED velocity, DOPs and log, three times
my @LAYOUT = (([0xFFFF, 4], [0x0102, 11], [0x020A, 34], [0x020E, 22], [0x0208, 15], [0x0401, 20]) x 3);

# the frame that the cases damage; its payload has 22 bytes
my $VICTIM = 3;

sub crc16($) {
    my ($data) = @_;
    my $crc = 0;
    foreach my $byte (unpack('C*', $data)) {
        $crc ^= $byte << 8;
        foreach (1 .. 8) {
            $crc = ($crc & 0x8000) ? (($crc << 1) ^ 0x1021) : ($crc << 1);
            $crc &= 0xFFFF;
        }
    }
    return $crc;
}

# return an SBP frame with a correct CRC
sub frame($$$) {
    my ($msg_type, $sender, $payload) = @_;
    my $body = pack('vvC', $msg_type, $sender, length($payload)) . $payload;
    return "\x55" . $body . pack('v', crc16($body));
}

# ASCII bytes, so that the text of the log messages decodes
sub payload($$) {
    my ($seed, $length) = @_;
    return join('', map { chr(($seed * 31 + $_ * 7) % 128) } 0 .. $length - 1);
}

my @FRAMES = map { frame($LAYOUT[$_][0], 0x1234, payload($_, $LAYOUT[$_][1])) } 0 .. $#LAYOUT;

sub set_byte($$$) {
    my ($data, $index, $value) = @_;
    substr($data, $index, 1) = chr($value);
    return $data;
}

# return a hash that maps a case name to [input bytes, frames a reader returns]
sub cases() {
    my @f = @FRAMES;
    my $k = $VICTIM;
    my @without_k = @f[0 .. $k - 1, $k + 1 .. $#f];
    my $head = join('', @f[0 .. $k - 1]);
    my $rest = join('', @f[$k + 1 .. $#f]);
    my $before_tail = join('', @f[0 .. $#f - 3]);
    my $tail = join('', @f[$#f - 2 .. $#f]);
    die "tail too long" if(length($tail) >= 255 + 2);
    my $all = join('', @f);

    # a header whose declared payload ends at the end of the input, so that
    # only the CRC is missing
    my $header_to_end = substr($STRAY_HEADER, 0, 5) . chr(length($tail));

    return (
        clean => [$all, \@f],
        bad_crc => [$head . set_byte($f[$k], 6, ord(substr($f[$k], 6, 1)) ^ 0xFF) . $rest, \@without_k],
        length_too_long => [$head . set_byte($f[$k], 5, 0xFF) . $rest, \@without_k],
        length_too_short => [$head . set_byte($f[$k], 5, 1) . $rest, \@without_k],
        stray_preamble => [$head . $STRAY_HEADER . $f[$k] . $rest, \@f],
        stray_preamble_at_end => [$before_tail . $STRAY_HEADER . $tail, \@f],
        stray_header_without_crc_at_end => [$before_tail . $header_to_end . $tail, \@f],
        single_stray_preamble => [$head . "\x55" . $f[$k] . $rest, \@f],
        cut_off_last_frame => [substr($all, 0, length($all) - 3), [@f[0 .. $#f - 1]]],
        stray_zero => [$head . "\x00" . $f[$k] . $rest, \@f],
        garbage_run => [$head . $GARBAGE . $f[$k] . $rest, \@f],
        empty => ['', []],
        only_garbage => [$GARBAGE, []],
    );
}

sub frame_bytes($) {
    my ($msg) = @_;
    my $header = pack('vvC', $msg->{msg_type}, $msg->{sender}, $msg->{length});
    return "\x55" . $header . decode_base64($msg->{payload}) . pack('v', $msg->{crc});
}

sub read_messages($) {
    my ($fh) = @_;
    my $stream = BufferedKaitaiStream->new($fh, ParseUtils::SBP_MAX_FRAME_LEN);
    my @msgs;
    while(defined(my $msg = ParseUtils::next_message($stream))) {
        push(@msgs, $msg);
    }
    return @msgs;
}

sub read_frames_from_string($) {
    my ($data) = @_;
    open(my $fh, '<', \$data) or die;
    binmode $fh;
    return map { unpack('H*', frame_bytes($_)) } read_messages($fh);
}

sub read_frames_from_short_reads($) {
    my ($data) = @_;
    local *TRICKLE;
    tie *TRICKLE, 'TrickleHandle', $data;
    return map { unpack('H*', frame_bytes($_)) } read_messages(\*TRICKLE);
}

my %cases = cases();
foreach my $name (sort keys %cases) {
    my ($data, $expected) = @{$cases{$name}};
    my @expected = map { unpack('H*', $_) } @$expected;
    is_deeply([read_frames_from_string($data)], \@expected, "$name returns the valid frames");
    is_deeply([read_frames_from_short_reads($data)], \@expected, "$name returns the valid frames from short reads");
}

{
    my $data = join('', @FRAMES);
    open(my $fh, '<', \$data) or die;
    binmode $fh;
    my @msgs = read_messages($fh);
    is(scalar(@msgs), scalar(@FRAMES), "known message types: all frames");
    foreach my $i (0 .. $#msgs) {
        isnt(ref($msgs[$i]), 'HASH', "known message type $LAYOUT[$i][0] is decoded");
    }
    is($msgs[0]->flags(), unpack('V', payload(0, 4)), "heartbeat flags");
}

{
    my $unknown = frame(0x1234, 7, 'abc');
    my $zero = "\x55" . ("\x00" x 7); # type 0, sender 0, no payload, CRC 0
    my $data = $FRAMES[0] . $unknown . $FRAMES[1] . $zero . $FRAMES[2];
    is_deeply([read_frames_from_string($data)],
              [map { unpack('H*', $_) } ($FRAMES[0], $unknown, $FRAMES[1], $zero, $FRAMES[2])],
              "unknown message types are returned");
    open(my $fh, '<', \$data) or die;
    binmode $fh;
    my @msgs = read_messages($fh);
    is_deeply({%{$msgs[1]}},
              {preamble => 0x55, msg_type => 0x1234, sender => 7, length => 3, payload => 'YWJj', crc => 0xD062},
              "unknown message type with payload");
    is_deeply({%{$msgs[3]}},
              {preamble => 0x55, msg_type => 0, sender => 0, length => 0, payload => '', crc => 0},
              "unknown message type without payload");
    SKIP: {
        # sbp2json.pl encodes with JSON::XS
        eval { require JSON::XS; 1 } or skip("JSON::XS is not installed", 1);
        my $json = JSON::XS->new->convert_blessed->canonical;
        is($json->encode($msgs[1]),
           q({"crc":53346,"length":3,"msg_type":4660,"payload":"YWJj","preamble":85,"sender":7}),
           "unknown message type as JSON");
    }
}

{
    my $short = frame(0x0102, 7, "\x01\x02"); # MSG_GPS_TIME has an 11-byte payload
    my $data = $FRAMES[0] . $short . $FRAMES[1];
    open(my $fh, '<', \$data) or die;
    binmode $fh;
    my @msgs = read_messages($fh);
    is_deeply([map { unpack('H*', frame_bytes($_)) } @msgs],
              [map { unpack('H*', $_) } ($FRAMES[0], $short, $FRAMES[1])],
              "a frame whose payload does not decode is returned");
    is_deeply({%{$msgs[1]}},
              {preamble => 0x55, msg_type => 0x0102, sender => 7, length => 2, payload => 'AQI=',
               crc => unpack('v', substr($short, -2))},
              "a frame whose payload does not decode is returned undecoded");
}

done_testing();
