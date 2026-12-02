use strict;
use warnings;
use IO::KaitaiStruct;
use KaitaiSbp::Table;


# add custom serialisation logic to base class
sub IO::KaitaiStruct::Struct::TO_JSON {
    my $self = shift;

    my %hash = map { $_ => $self->{$_} } grep { substr($_, 0, 1) ne '_' } keys %$self;
    return \%hash;
}


# wrapper object which allows KaitaiStream to be used with inputs which do
# not support seeking
package BufferedKaitaiStream;

our @ISA = qw(IO::KaitaiStruct::Stream);

use constant SBP_HEADER_LEN => 6;

sub new {
    my ($class, $fp, $max_buf_size) = @_;

    my $buf = '';

    my $fd;
    open $fd, '<', \$buf or return undef;
    binmode $fd;

    my $self = IO::KaitaiStruct::Stream->new($fd);

    bless $self, $class;

    $self->{fp} = $fp;
    $self->{buf} = \$buf;
    $self->{max_buf_size} = $max_buf_size;
    $self->{input_ended} = 0;

    $self->fill_buffer();

    return $self;
}


# discard processed data, then read until the buffer contains 'max_buf_size'
# bytes or the input ends
sub fill_buffer($) {
    my ($self) = @_;

    my $pos = tell($self->{_io});
    ${$self->{buf}} = substr(${$self->{buf}}, $pos); # remove consumed bytes
    while(length(${$self->{buf}}) < $self->{max_buf_size} && !$self->{input_ended}) {
        my $read_data;
        my $read_len = read($self->{fp}, $read_data, $self->{max_buf_size} - length(${$self->{buf}}));
        if($read_len) {
            ${$self->{buf}} .= $read_data;
        } else {
            $self->{input_ended} = 1;
        }
    }

    $self->seek(0);
}


# get bytes required to compute CRC
sub get_crc_bytes($$) {
    my ($self, $payload_len) = @_;

    return substr(${$self->{buf}}, 1, &SBP_HEADER_LEN + $payload_len - 1);
}


package ParseUtils;

use MIME::Base64;
use Digest::CRC qw(crc);

use constant SBP_PREAMBLE => 0x55;
use constant SBP_HEADER_LEN => 6;
use constant SBP_CRC_LEN => 2;
use constant SBP_MAX_FRAME_LEN => SBP_HEADER_LEN + 255 + SBP_CRC_LEN;


# return the length of the SBP frame at the start of $buf, or undef if $buf
# does not start with a complete frame with a correct CRC
sub get_frame_len($) {
    my ($buf) = @_;

    return undef if(length($buf) < SBP_HEADER_LEN || ord($buf) != SBP_PREAMBLE);
    my $payload_len = ord(substr($buf, SBP_HEADER_LEN - 1, 1));
    my $frame_len = SBP_HEADER_LEN + $payload_len + SBP_CRC_LEN;
    return undef if(length($buf) < $frame_len);

    my $crc_read = unpack('v', substr($buf, SBP_HEADER_LEN + $payload_len, SBP_CRC_LEN));
    my $crc_expected = crc(substr($buf, 1, SBP_HEADER_LEN + $payload_len - 1), 16, 0, 0, 0, 0x1021, 0, 0);
    if($crc_read != $crc_expected) {
        print STDERR "Bad CRC: $crc_read vs $crc_expected\n";
        return undef;
    }

    return $frame_len;
}


# decode the SBP frame $frame at the start of $stream
#
# A frame of a message type that the table does not hold, or with a payload
# that does not decode, is returned undecoded, with the structure of sbp2json
# output for such a message.
sub decode_frame($$) {
    my ($stream, $frame) = @_;

    my ($msg_type, $sender, $length) = unpack('vvC', substr($frame, 1, SBP_HEADER_LEN - 1));
    # a hash lookup turns its key into a string, and JSON::XS encodes such a
    # value as a string, so look up a copy
    my $msg_type_key = $msg_type;
    if(exists($Table::SbpMessage::TABLE{$msg_type_key})) {
        my $msg = eval { get_flattened_msg(Table::SbpMessage->new($stream)) };
        return $msg if(defined($msg));
    }

    return {
        preamble => SBP_PREAMBLE,
        msg_type => $msg_type,
        sender => $sender,
        length => $length,
        payload => encode_base64(substr($frame, SBP_HEADER_LEN, $length), ''),
        crc => unpack('v', substr($frame, SBP_HEADER_LEN + $length, SBP_CRC_LEN)),
    };
}


# return the next SBP message from $stream, or undef at the end of the input
#
# $stream is a BufferedKaitaiStream with a 'max_buf_size' of at least
# SBP_MAX_FRAME_LEN. A message is returned only for a complete frame with a
# correct CRC. When a candidate frame fails the CRC check, or the input ends
# inside it, the search for the next preamble resumes at the byte after its
# preamble.
sub next_message($) {
    my ($stream) = @_;

    while(1) {
        # fill_buffer() keeps 'max_buf_size' bytes in the buffer until the
        # input ends, so a candidate frame that runs past the end of the
        # buffer is cut off by the end of the input
        $stream->fill_buffer();
        my $buf = ${$stream->{buf}};
        return undef if(length($buf) == 0);

        my $frame_len = get_frame_len($buf);
        if(!defined($frame_len)) {
            $stream->seek(1);
            next;
        }

        my $msg = decode_frame($stream, substr($buf, 0, $frame_len));
        $stream->seek($frame_len);
        return $msg;
    }
}


# convert KaitaiStruct object to have similar structure to sbp2json output
sub get_flattened_msg($) {
    my $obj = shift;
    my $payload = $obj->{'payload'};

    $payload->{'preamble'} = ord($obj->{'preamble'});
    $payload->{'msg_type'} = $obj->{'msg_type'};
    $payload->{'sender'} = $obj->{'sender'};
    $payload->{'length'} = $obj->{'length'};
    $payload->{'_io'}->seek(0);
    $payload->{'payload'} = encode_base64($payload->{'_io'}->read_bytes_full(), '');
    $payload->{'crc'} = $obj->{'crc'};

    return $payload;
}


1;
