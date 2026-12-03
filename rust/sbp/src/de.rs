use std::{
    convert::TryInto,
    io,
    time::{Duration, Instant},
};

use bytes::{Buf, Bytes, BytesMut};
use dencode::FramedRead;

#[cfg(feature = "async")]
use futures::StreamExt;

use crate::{
    CRC_LEN, HEADER_LEN, HandleParseError, MAX_FRAME_LEN, PAYLOAD_INDEX, PREAMBLE, Sbp,
    messages::{SbpMsgParseError, invalid::Invalid},
};

/// Deserialize the IO stream into an iterator of messages. See [`Framer`] for how the input is
/// split into frames.
///
/// # Example
///
/// ```
/// use std::io::Cursor;
///
/// use sbp::messages::logging::MsgLog;
///
/// fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let mut data = Vec::new();
///     sbp::to_writer(
///         &mut data,
///         &MsgLog {
///             sender_id: Some(1),
///             level: 1,
///             text: String::from("hello").into(),
///         },
///     )?;
///     sbp::to_writer(
///         &mut data,
///         &MsgLog {
///             sender_id: Some(1),
///             level: 1,
///             text: String::from("world").into(),
///         },
///     )?;
///     let messages = sbp::iter_messages(Cursor::new(data));
///     assert_eq!(messages.count(), 2);
///     Ok(())
/// }
/// ```
pub fn iter_messages<R: io::Read>(input: R) -> impl Iterator<Item = Result<Sbp, Error>> {
    Decoder::new(input)
}

/// Deserialize IO stream into iterator of raw frames. See [`Framer`] for how the input is split
/// into frames.
pub fn iter_frames<R: io::Read>(input: R) -> impl Iterator<Item = Result<Frame, Error>> {
    Framer::new(input)
}

/// Deserialize the IO stream into an iterator of messages. Provide a timeout
/// for the maximum allowed duration without a successful message.
pub fn iter_messages_with_timeout<R: io::Read>(
    input: R,
    timeout_duration: Duration,
) -> impl Iterator<Item = Result<Sbp, Error>> {
    TimeoutDecoder::new(input, timeout_duration).map(|res| res.and_then(|frame| frame.to_sbp()))
}

/// Deserialize the IO stream into an iterator of frames. Provide a timeout
/// for the maximum allowed duration without a successful message.
pub fn iter_frames_with_timeout<R: io::Read>(
    input: R,
    timeout_duration: Duration,
) -> impl Iterator<Item = Result<Frame, Error>> {
    TimeoutDecoder::new(input, timeout_duration)
}

/// Deserialize the async IO stream into an stream of messages.
#[cfg(feature = "async")]
pub fn stream_messages<R: futures::AsyncRead + Unpin>(
    input: R,
) -> impl futures::Stream<Item = Result<Sbp, Error>> {
    Decoder::new(input)
}

#[cfg(feature = "async")]
pub fn stream_messages_with_timeout<R: futures::AsyncRead + Unpin>(
    input: R,
    timeout_duration: Duration,
) -> impl futures::Stream<Item = Result<Sbp, Error>> {
    TimeoutDecoder::new(input, timeout_duration).map(|res| res.and_then(|frame| frame.to_sbp()))
}

/// Deserialize the async IO stream into stream of frames
#[cfg(feature = "async")]
pub fn stream_frames<R: futures::AsyncRead + Unpin>(
    input: R,
) -> impl futures::Stream<Item = Result<Frame, Error>> {
    Framer::new(input)
}

#[cfg(feature = "async")]
pub fn stream_frames_with_timeout<R: futures::AsyncRead + Unpin>(
    input: R,
    timeout_duration: Duration,
) -> impl futures::Stream<Item = Result<Frame, Error>> {
    TimeoutDecoder::new(input, timeout_duration)
}

/// All errors that can occur while reading messages.
#[derive(Debug)]
pub enum Error {
    SbpMsgParseError(SbpMsgParseError),
    CrcError(CrcError),
    IoError(io::Error),
}

impl HandleParseError<Sbp> for Error {
    fn handle_parse_error(self) -> Sbp {
        match self {
            Error::SbpMsgParseError(e) => Invalid::from(e).into(),
            Error::CrcError(e) => Invalid::from(e).into(),
            Error::IoError(e) => {
                panic!("unrecoverable I/O error: {}", e);
            }
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::SbpMsgParseError(e) => e.fmt(f),
            Error::CrcError(e) => e.fmt(f),
            Error::IoError(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl From<SbpMsgParseError> for Error {
    fn from(e: SbpMsgParseError) -> Self {
        Error::SbpMsgParseError(e)
    }
}

impl From<CrcError> for Error {
    fn from(e: CrcError) -> Self {
        Error::CrcError(e)
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::IoError(e)
    }
}

#[derive(Debug, Clone)]
pub struct CrcError {
    pub msg_type: Option<u16>,
    pub sender_id: Option<u16>,
    pub crc: Option<u16>,
    pub invalid_frame: Vec<u8>,
}

impl std::fmt::Display for CrcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "crc validation failed: sender_id={:#02X?} msg_type={:#02X?} crc={:#02X?}",
            self.msg_type, self.sender_id, self.crc
        )
    }
}

impl std::error::Error for CrcError {}

/// The SBP frames in a reader, as an iterator (or with the `async` feature, as a stream).
///
/// A candidate frame starts at a preamble byte. Each `Ok` item is a complete frame with a
/// correct CRC. A complete candidate with a wrong CRC gives an [`Error::CrcError`] item, and the
/// search for the next frame starts again at the byte after its preamble, so a good frame inside
/// the span of the bad candidate is returned. One damaged frame can thus give more than one
/// `CrcError`. When the reader ends, a candidate that the end cuts off also gives a `CrcError`,
/// with `crc` set to `None`.
///
/// The span of a dropped candidate is its declared span, extended up to the next preamble, but
/// at most [`MAX_FRAME_LEN`] bytes or up to the end of the input. Bytes that the search skips
/// inside the span of a dropped candidate go into the `invalid_frame` of a `CrcError`, up to the
/// next preamble or the end of that span. The other fields of a `CrcError` describe its
/// candidate; they are `None` for bytes that follow a frame inside such a span. So each byte of
/// the span of a dropped candidate is in exactly one frame or `invalid_frame`. Other bytes
/// outside frames are dropped.
pub struct Framer<R>(FramedRead<R, FramerImpl>);

impl<R> Framer<R> {
    pub fn new(reader: R) -> Self {
        Self(FramedRead::new(reader, FramerImpl::default()))
    }
}

impl<R: io::Read> Iterator for Framer<R> {
    type Item = Result<Frame, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        next_item(&mut self.0)
    }
}

#[cfg(feature = "async")]
impl<R: futures::AsyncRead + Unpin> futures::Stream for Framer<R> {
    type Item = Result<Frame, Error>;
    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        std::pin::Pin::new(&mut self.0).poll_next(cx)
    }
}

/// The SBP messages in a reader, as an iterator (or with the `async` feature, as a stream). The
/// input is split into frames as in [`Framer`].
pub struct Decoder<R>(FramedRead<R, FramerImpl>);

impl<R> Decoder<R> {
    pub fn new(reader: R) -> Self {
        Decoder(FramedRead::new(reader, FramerImpl::default()))
    }
}

impl<R: io::Read> Iterator for Decoder<R> {
    type Item = Result<Sbp, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        next_item(&mut self.0).map(|f| f.and_then(|frame| frame.to_sbp()))
    }
}

#[cfg(feature = "async")]
impl<R: futures::AsyncRead + Unpin> futures::Stream for Decoder<R> {
    type Item = Result<Sbp, Error>;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        let frame = match futures::ready!(std::pin::Pin::new(&mut self.0).poll_next(cx)) {
            Some(Ok(frame)) => frame,
            Some(Err(e)) => return std::task::Poll::Ready(Some(Err(e))),
            None => return std::task::Poll::Ready(None),
        };
        std::task::Poll::Ready(Some(frame.to_sbp()))
    }
}

/// Splits a byte stream into frames as described in [`Framer`].
#[derive(Debug, Clone, Default)]
struct FramerImpl {
    /// Set by [`EndInput::end_input`]: the next `decode` call acts as `decode_eof`.
    input_ended: bool,
    /// The number of bytes at the start of the buffer that lie in the span of a dropped
    /// candidate. Before the end of the input it is at most the length of the buffer.
    dropped_span: usize,
}

impl FramerImpl {
    /// Removes the next frame from `src` and returns it, or removes the bytes that the search
    /// skips before it. Returns `None` if `src` needs more bytes.
    fn next_frame(
        &mut self,
        src: &mut BytesMut,
        input_ended: bool,
    ) -> Result<Option<Frame>, Error> {
        let start = src.iter().position(|b| b == &PREAMBLE).unwrap_or(src.len());
        if start.min(self.dropped_span) > 0 {
            return Err(self.skip(src, 0, (None, None, None)).into());
        }
        self.consume(start);
        src.advance(start);
        let end = src
            .get(PAYLOAD_INDEX)
            .map(|&len| HEADER_LEN + len as usize + CRC_LEN);
        match end {
            Some(end) if end <= src.len() => {
                let (body, crc) = src[1..end].split_at(end - 1 - CRC_LEN);
                if crc16::State::<crc16::XMODEM>::calculate(body)
                    == u16::from_le_bytes([crc[0], crc[1]])
                {
                    self.consume(end);
                    return Ok(Some(Frame(src.split_to(end))));
                }
            }
            _ if input_ended && !src.is_empty() => {}
            _ => {
                src.reserve(MAX_FRAME_LEN);
                return Ok(None);
            }
        }
        // Drop the candidate: its CRC is wrong, or the end of the input cuts it off. Its span
        // goes up to the next preamble, at most MAX_FRAME_LEN bytes or up to the end of `src`.
        let next = src
            .iter()
            .take(MAX_FRAME_LEN)
            .skip(1)
            .position(|b| b == &PREAMBLE);
        let to_next = match next {
            Some(i) => i + 1,
            None if input_ended || src.len() >= MAX_FRAME_LEN => src.len().min(MAX_FRAME_LEN),
            None => {
                src.reserve(MAX_FRAME_LEN);
                return Ok(None);
            }
        };
        let span = end.map_or(to_next, |end| end.max(to_next));
        let u16_at = |i: usize| src.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
        let crc = end.and_then(|end| u16_at(end - CRC_LEN));
        let fields = (u16_at(1), u16_at(3), crc);
        self.dropped_span = self.dropped_span.max(span);
        Err(self.skip(src, 1, fields).into())
    }

    /// Removes the bytes at the start of `src` that the search skips: up to the next preamble
    /// at or after `from`, but no further than `dropped_span`. Returns them in a [`CrcError`]
    /// with the message type, sender and CRC in `fields`.
    fn skip(
        &mut self,
        src: &mut BytesMut,
        from: usize,
        (msg_type, sender_id, crc): (Option<u16>, Option<u16>, Option<u16>),
    ) -> CrcError {
        let next = src.iter().skip(from).position(|b| b == &PREAMBLE);
        let len = next.map_or(src.len(), |i| i + from).min(self.dropped_span);
        self.consume(len);
        CrcError {
            msg_type,
            sender_id,
            crc,
            invalid_frame: src.split_to(len).to_vec(),
        }
    }

    /// Updates `dropped_span` for the removal of `len` bytes from the start of the buffer.
    fn consume(&mut self, len: usize) {
        self.dropped_span = self.dropped_span.saturating_sub(len);
    }
}

impl dencode::Decoder for FramerImpl {
    type Item = Frame;
    type Error = Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        let input_ended = std::mem::take(&mut self.input_ended);
        self.next_frame(src, input_ended)
    }

    fn decode_eof(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        self.next_frame(src, true)
    }
}

/// A decoder that can be told that the reader has ended.
trait EndInput {
    /// Makes the next `decode` call act as `decode_eof`.
    fn end_input(&mut self);
}

impl EndInput for FramerImpl {
    fn end_input(&mut self) {
        self.input_ended = true;
    }
}

/// Returns the next item of a sync `FramedRead`.
///
/// The sync `FramedRead` of dencode 0.3 ends when the reader returns no bytes, and it does not
/// call `decode_eof`. So if bytes are left in its buffer then, this tells the decoder that the
/// input has ended and asks once more. The async `FramedRead` calls `decode_eof` itself.
fn next_item<R: io::Read, D: dencode::Decoder + EndInput>(
    framed: &mut FramedRead<R, D>,
) -> Option<Result<D::Item, D::Error>> {
    framed.next().or_else(|| {
        if framed.buffer().is_empty() {
            return None;
        }
        framed.decoder_mut().end_input();
        framed.next()
    })
}

/// The wire representation of an SBP message.
#[derive(Debug, Clone)]
pub struct Frame(BytesMut);

impl Frame {
    pub fn msg_type(&self) -> Option<u16> {
        self.as_bytes()
            .get(1..3)
            .and_then(|slice| TryInto::<[u8; 2]>::try_into(slice).ok())
            .map(u16::from_le_bytes)
    }

    pub fn sender_id(&self) -> Option<u16> {
        self.as_bytes()
            .get(3..5)
            .and_then(|slice| TryInto::<[u8; 2]>::try_into(slice).ok())
            .map(u16::from_le_bytes)
    }
    pub fn payload_len(&self) -> Option<usize> {
        self.as_bytes().get(PAYLOAD_INDEX).map(|&x| x as usize)
    }

    pub fn payload(&self) -> Option<&[u8]> {
        self.payload_len()
            .and_then(|payload_len| self.as_bytes().get(HEADER_LEN..HEADER_LEN + payload_len))
    }

    pub fn crc(&self) -> Option<u16> {
        self.payload_len()
            .and_then(|payload_len| {
                let start = HEADER_LEN + payload_len;
                self.as_bytes().get(start..start + CRC_LEN)
            })
            .and_then(|slice| TryInto::<[u8; CRC_LEN]>::try_into(slice).ok())
            .map(u16::from_le_bytes)
    }

    pub fn check_crc(&self) -> Result<u16, CrcError> {
        let given = self.crc();
        let measured_crc = self
            .payload_len()
            .and_then(|payload_len| self.as_bytes().get(1..HEADER_LEN + payload_len))
            .map(crc16::State::<crc16::XMODEM>::calculate);

        match (given, measured_crc) {
            (Some(given), Some(crc)) if given == crc => Ok(given),
            (given, _measured) => Err(CrcError {
                msg_type: self.msg_type(),
                sender_id: self.sender_id(),
                crc: given,
                invalid_frame: self.as_bytes().to_vec(),
            }),
        }
    }

    pub fn len(&self) -> usize {
        self.as_bytes().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn to_sbp(&self) -> Result<Sbp, Error> {
        self.check_crc()?;

        match (self.msg_type(), self.sender_id(), self.payload()) {
            (Some(msg_type), Some(sender_id), Some(payload)) => {
                Ok(Sbp::from_parts(msg_type, sender_id, payload)?)
            }
            (msg_type, sender_id, _payload) => Err(CrcError {
                msg_type,
                sender_id,
                crc: self.crc(),
                invalid_frame: self.as_bytes().to_vec(),
            }
            .into()),
        }
    }

    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.chunk()
    }
}

impl From<Frame> for BytesMut {
    fn from(Frame(buf): Frame) -> Self {
        buf
    }
}

impl From<Frame> for Bytes {
    fn from(Frame(buf): Frame) -> Self {
        buf.into()
    }
}

struct TimeoutDecoderImpl<D> {
    timeout_duration: Duration,
    last_msg_received: Instant,
    inner: D,
}

impl<D> TimeoutDecoderImpl<D> {
    fn new(inner: D, timeout_duration: Duration) -> Self {
        Self {
            inner,
            timeout_duration,
            last_msg_received: Instant::now(),
        }
    }
}

impl<D: dencode::Decoder> TimeoutDecoderImpl<D> {
    /// Runs `decode` on the inner decoder unless the timeout has passed, and restarts the
    /// timeout when it returns an item.
    fn decode_with(
        &mut self,
        decode: impl FnOnce(&mut D) -> Result<Option<D::Item>, D::Error>,
    ) -> Result<Option<D::Item>, D::Error> {
        if self.last_msg_received.elapsed() > self.timeout_duration {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "timeout").into());
        }
        let next = decode(&mut self.inner)?;
        if next.is_some() {
            self.last_msg_received = Instant::now();
        }
        Ok(next)
    }
}

impl<D: dencode::Decoder> dencode::Decoder for TimeoutDecoderImpl<D> {
    type Item = D::Item;
    type Error = D::Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        self.decode_with(|inner| inner.decode(src))
    }

    fn decode_eof(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        self.decode_with(|inner| inner.decode_eof(src))
    }
}

impl<D: EndInput> EndInput for TimeoutDecoderImpl<D> {
    fn end_input(&mut self) {
        self.inner.end_input();
    }
}

struct TimeoutDecoder<R>(FramedRead<R, TimeoutDecoderImpl<FramerImpl>>);

impl<R> TimeoutDecoder<R> {
    pub fn new(reader: R, timeout: Duration) -> Self {
        Self(FramedRead::new(
            reader,
            TimeoutDecoderImpl::new(FramerImpl::default(), timeout),
        ))
    }
}

impl<R: io::Read> Iterator for TimeoutDecoder<R> {
    type Item = Result<Frame, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        next_item(&mut self.0)
    }
}

#[cfg(feature = "async")]
impl<R: futures::AsyncRead + Unpin> futures::Stream for TimeoutDecoder<R> {
    type Item = Result<Frame, Error>;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        match futures::ready!(std::pin::Pin::new(&mut self.0).poll_next(cx)) {
            Some(Ok(frame)) => std::task::Poll::Ready(Some(Ok(frame))),
            Some(Err(e)) => std::task::Poll::Ready(Some(Err(e))),
            None => std::task::Poll::Ready(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use bytes::BufMut;
    use dencode::Decoder;
    use std::{
        convert::TryInto,
        io::{Cursor, Write},
    };

    use crate::{
        messages::{invalid::Invalid, navigation::MsgBaselineEcef},
        wire_format::WireFormat,
    };

    use super::*;

    struct NeverPreambleReader;

    impl std::io::Read for NeverPreambleReader {
        fn read(&mut self, mut buf: &mut [u8]) -> std::io::Result<usize> {
            buf.write_all(&[0])?;
            Ok(1)
        }
    }

    /// Test iter_messages_with_timeout for handling a reader that never returns a PREAMBLE.
    #[test]
    fn test_iter_messages_with_timeout() {
        let rdr = NeverPreambleReader;
        let timeout_duration = Duration::from_secs(2);
        let now = Instant::now();
        let mut messages = iter_messages_with_timeout(rdr, timeout_duration);
        assert!(matches!(
            messages.next().unwrap().unwrap_err(),
            Error::IoError(_)
        ));
        assert!(now.elapsed() >= timeout_duration);
    }

    /// Test parsing when we don't have enough data for a frame message
    #[test]
    fn test_parse_frame_incomplete() {
        let packet = [
            0x55u8, 0x0b, 0x02, 0xd3, 0x88, 0x14, 0x28, 0xf4, 0x7a, 0x13, 0x96, 0x62, 0xee, 0xff,
            0xbe, 0x40, 0x14, 0x00, 0xf6, 0xa3, 0x09, 0x00, 0x00, 0x00, 0x0e, 0x00, 0xdb,
        ];
        let missing_byte = 0xbf;
        let mut buf = BytesMut::from(&packet[..]);

        let res = FramerImpl::default().decode(&mut buf).unwrap();
        assert!(res.is_none());
        assert_eq!(buf.len(), packet.len());

        buf.put_u8(missing_byte);

        let res = FramerImpl::default().decode(&mut buf).unwrap().unwrap();
        assert_eq!(res.msg_type(), Some(523)); // 0x020B
        assert_eq!(res.sender_id(), Some(35027)); // 0x88D3
        assert_eq!(
            res.payload().unwrap(),
            BytesMut::from(&packet[HEADER_LEN..packet.len() - 1])
        );
        assert!(buf.is_empty());
    }

    #[test]
    fn test_parse_nothing() {
        let data = vec![0u8; 1000];
        let mut bytes = BytesMut::from(&data[..]);
        assert_eq!(bytes.len(), 1000);
        assert!(FramerImpl::default().decode(&mut bytes).unwrap().is_none());
    }

    #[test]
    fn test_parse_bad_message() {
        // Properly framed data but the payload isn't right given the message type
        let data: Vec<u8> = vec![0x55, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x65, 0x8D];
        let input = Cursor::new(data.clone());
        let mut msgs = iter_messages(input);
        if let Some(Err(Error::SbpMsgParseError(e))) = msgs.next() {
            let invalid = Invalid::from(e);
            assert_eq!(
                invalid,
                Invalid {
                    msg_id: Some(257),
                    sender_id: Some(257),
                    crc: Some(36197),
                    invalid_frame: data
                }
            )
        } else {
            panic!(
                "expecting unable to parse error because message is framed \
            but not valid"
            );
        }
        // msgs should be exhausted
        assert_eq!(msgs.count(), 0);
    }

    #[test]
    fn test_iter_messages() {
        let mut payload = vec![
            0x55u8, 0x0b, 0x02, 0xd3, 0x88, 0x14, 0x28, 0xf4, 0x7a, 0x13, 0x96, 0x62, 0xee, 0xff,
            0xbe, 0x40, 0x14, 0x00, 0xf6, 0xa3, 0x09, 0x00, 0x00, 0x00, 0x0e, 0x00, 0xdb, 0xbf,
        ];
        payload.extend(payload.clone());
        let input = Cursor::new(payload);
        let mut count = 0;
        for msg in iter_messages(input) {
            assert!(msg.is_ok());
            count += 1;
        }
        assert_eq!(count, 2);
    }

    /// A candidate that the end of the input cuts off gives no message, but a `CrcError` that
    /// holds its bytes.
    #[test]
    fn test_no_message_if_improperly_framed() {
        let corrupted_input: Vec<u8> = vec![
            0x55, 0x28, 0x61, 0xb2, 0x99, 0xba, 0xd6, 0x1d, 0x42, 0x15, 0xf7, 0x9f, 0x36, 0xf8,
            0xca, 0x72, 0x97, 0x41, 0xaf, 0x29, 0xb9, 0x0b, 0xf1, 0x0e, 0xd3, 0x1d, 0xef, 0xab,
            0xd4, 0x70, 0xac, 0x1e, 0x02, 0x71, 0xa0, 0x59, 0xc1, 0x78, 0x95, 0x5d, 0xf9, 0xe5,
            0xf9, 0x00, 0x6a, 0x38, 0x06, 0x69, 0x06, 0x8d, 0xf1, 0x80, 0xa3, 0xe2, 0xa1, 0x3c,
            0x6b, 0xab, 0x42, 0xe8, 0x18, 0x0a, 0xf0, 0x70,
        ];
        assert!(corrupted_input[PAYLOAD_INDEX] as usize > corrupted_input.len());
        let mut msgs = iter_messages(Cursor::new(corrupted_input.clone()));
        match msgs.next() {
            Some(Err(Error::CrcError(e))) => {
                assert_eq!(e.crc, None);
                assert_eq!(e.invalid_frame, corrupted_input);
            }
            other => panic!("expecting a CrcError for the cut-off frame, got {other:?}"),
        }
        assert!(msgs.next().is_none());
    }
    #[test]
    fn test_parse_crc_error() {
        let valid_message = vec![
            0x55, 0x0b, 0x02, 0xd3, 0x88, 0x14, 0x28, 0xf4, 0x7a, 0x13, 0x96, 0x62, 0xee, 0xff,
            0xbe, 0x40, 0x14, 0x00, 0xf6, 0xa3, 0x09, 0x00, 0x00, 0x00, 0x0e, 0x00, 0xdb, 0xbf,
            0xde, 0xad, 0xbe, 0xef,
        ];

        // A mostly valid message
        let invalid_message_bytes = {
            let mut invalid = valid_message.clone();
            // add one to one of the bytes in the header to intentionally cause a CRC error
            invalid[1] += 1;
            invalid
        };

        let packet: Vec<_> = invalid_message_bytes
            .iter()
            .cloned()
            .chain(valid_message)
            .collect();

        let mut msgs = iter_messages(Cursor::new(packet));

        let crc_err = if let Some(Err(Error::CrcError(inner_err))) = msgs.next() {
            inner_err
        } else {
            panic!("expecting CrcError because CRC is incorrect.")
        };

        let invalid_msg = Invalid::from(crc_err);
        assert_eq!(
            invalid_msg,
            Invalid {
                msg_id: Some(524),
                sender_id: Some(35027),
                crc: Some(49115),
                // The bytes up to the next preamble: the frame and the 4 bytes after it.
                invalid_frame: invalid_message_bytes,
            }
        );

        let res = msgs.next().unwrap();
        assert!(res.is_ok());
    }

    #[test]
    fn test_invalid_utf8() {
        let packet = vec![
            0x55, 0xa7, 0x0, 0x0, 0x10, 0x48, 0x8, 0x0, 0x73, 0x6f, 0x6c, 0x75, 0x74, 0x69, 0x6f,
            0x6e, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
            0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xb6, 0xe8, 0xab,
        ];
        let mut msgs = iter_messages(Cursor::new(packet));

        let sbp_result = msgs.next().unwrap();
        assert!(sbp_result.is_ok());

        let sbp_message = sbp_result.unwrap();
        assert_eq!(sbp_message.len(), 72);
    }

    #[test]
    fn test_decode_sbp() {
        let packet = BytesMut::from(
            &[
                0x55u8, 0x0b, 0x02, 0xd3, 0x88, 0x14, 0x28, 0xf4, 0x7a, 0x13, 0x96, 0x62, 0xee,
                0xff, 0xbe, 0x40, 0x14, 0x00, 0xf6, 0xa3, 0x09, 0x00, 0x00, 0x00, 0x0e, 0x00, 0xdb,
                0xbf,
            ][..],
        );
        let baseline_ecef_expectation = MsgBaselineEcef {
            sender_id: Some(0x88d3),
            accuracy: 0,
            flags: 0,
            n_sats: 14,
            tow: 326825000,
            x: -1154410,
            y: 1327294,
            z: 631798,
        };

        let msg = crate::de::Decoder::new(packet.reader())
            .next()
            .unwrap()
            .unwrap();

        let msg: MsgBaselineEcef = msg.try_into().unwrap();
        assert_eq!(msg.sender_id, baseline_ecef_expectation.sender_id);
        assert_eq!(msg.accuracy, baseline_ecef_expectation.accuracy);
        assert_eq!(msg.flags, baseline_ecef_expectation.flags);
        assert_eq!(msg.n_sats, baseline_ecef_expectation.n_sats);
        assert_eq!(msg.tow, baseline_ecef_expectation.tow);
        assert_eq!(msg.x, baseline_ecef_expectation.x);
        assert_eq!(msg.y, baseline_ecef_expectation.y);
        assert_eq!(msg.z, baseline_ecef_expectation.z);
    }

    /// Number of frames in [`frames`].
    const N_FRAMES: usize = 30;

    /// Index of the frame that the framing tests damage.
    const K: usize = 3;

    /// Valid MSG_LOG frames of 9 to 15 bytes. Only the first byte of each frame is a preamble,
    /// so a test knows every candidate in the data.
    fn frames() -> Vec<Vec<u8>> {
        let frames: Vec<_> = (0..N_FRAMES)
            .map(|i| {
                let msg = crate::messages::logging::MsgLog {
                    sender_id: Some(0x42),
                    level: 6,
                    text: "x".repeat(i % 7).into(),
                };
                crate::to_vec(&msg).unwrap()
            })
            .collect();
        for frame in &frames {
            assert!(!frame[1..].contains(&PREAMBLE));
        }
        frames
    }

    /// A reader that returns one byte per `read` call.
    struct ByteReader(Cursor<Vec<u8>>);

    impl io::Read for ByteReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = buf.len().min(1);
            io::Read::read(&mut self.0, &mut buf[..n])
        }
    }

    /// The `Ok` items of every reader in this module for `data`, as frame bytes. Each item uses
    /// up at least one byte, so a reader that gives more items than `data` has bytes does not
    /// end: this takes at most one item more and asserts that the reader ended before.
    fn ok_frames(data: &[u8]) -> Vec<(&'static str, Vec<Vec<u8>>)> {
        let limit = data.len() + 1;
        let ok = |items: Vec<Result<Vec<u8>, Error>>| {
            assert!(items.len() < limit, "the reader does not end");
            items.into_iter().filter_map(Result::ok).collect::<Vec<_>>()
        };
        let frame = |f: Result<Frame, Error>| f.map(|f| f.as_bytes().to_vec());
        let message = |m: Result<Sbp, Error>| m.map(|m| crate::to_vec(&m).unwrap());
        let timeout = Duration::from_secs(60);
        let cursor = || Cursor::new(data.to_vec());
        #[allow(unused_mut)]
        let mut result = vec![
            (
                "iter_frames",
                ok(iter_frames(cursor()).take(limit).map(frame).collect()),
            ),
            (
                "iter_messages",
                ok(iter_messages(cursor()).take(limit).map(message).collect()),
            ),
            (
                "iter_frames_with_timeout",
                ok(iter_frames_with_timeout(cursor(), timeout)
                    .take(limit)
                    .map(frame)
                    .collect()),
            ),
            (
                "iter_messages_with_timeout",
                ok(iter_messages_with_timeout(cursor(), timeout)
                    .take(limit)
                    .map(message)
                    .collect()),
            ),
            (
                "iter_frames, one byte per read",
                ok(iter_frames(ByteReader(cursor()))
                    .take(limit)
                    .map(frame)
                    .collect()),
            ),
        ];
        #[cfg(feature = "async")]
        {
            use futures::{StreamExt, executor::block_on, io::Cursor};
            let cursor = || Cursor::new(data.to_vec());
            result.extend([
                (
                    "stream_frames",
                    ok(block_on(
                        stream_frames(cursor()).take(limit).map(frame).collect(),
                    )),
                ),
                (
                    "stream_messages",
                    ok(block_on(
                        stream_messages(cursor()).take(limit).map(message).collect(),
                    )),
                ),
                (
                    "stream_frames_with_timeout",
                    ok(block_on(
                        stream_frames_with_timeout(cursor(), timeout)
                            .take(limit)
                            .map(frame)
                            .collect(),
                    )),
                ),
                (
                    "stream_messages_with_timeout",
                    ok(block_on(
                        stream_messages_with_timeout(cursor(), timeout)
                            .take(limit)
                            .map(message)
                            .collect(),
                    )),
                ),
            ]);
        }
        result
    }

    /// Asserts that every reader returns exactly `expected` for `data`.
    fn assert_frames(data: &[u8], expected: &[Vec<u8>]) {
        for (reader, got) in ok_frames(data) {
            assert_eq!(got, expected, "{reader}");
        }
    }

    /// The frames without frame `k`.
    fn without(frames: &[Vec<u8>], k: usize) -> Vec<Vec<u8>> {
        let mut frames = frames.to_vec();
        frames.remove(k);
        frames
    }

    /// The frames with frame `k` changed by `change`, as one byte stream.
    fn damage(frames: &[Vec<u8>], k: usize, change: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
        let mut frames = frames.to_vec();
        change(&mut frames[k]);
        frames.concat()
    }

    #[test]
    fn test_framing_clean() {
        let frames = frames();
        assert_frames(&frames.concat(), &frames);
    }

    #[test]
    fn test_framing_bad_crc() {
        let frames = frames();
        let data = damage(&frames, K, |f| f[HEADER_LEN] ^= 0x01);
        assert_frames(&data, &without(&frames, K));
    }

    #[test]
    fn test_framing_length_too_long() {
        let frames = frames();
        let data = damage(&frames, K, |f| f[PAYLOAD_INDEX] = 0xFF);
        assert!(data.len() - frames[..K].concat().len() > MAX_FRAME_LEN);
        assert_frames(&data, &without(&frames, K));
    }

    #[test]
    fn test_framing_length_too_short() {
        let frames = frames();
        let data = damage(&frames, K, |f| f[PAYLOAD_INDEX] = 1);
        assert_frames(&data, &without(&frames, K));
    }

    #[test]
    fn test_framing_stray_preamble() {
        let frames = frames();
        let data = damage(&frames, K, |f| {
            f.splice(0..0, [PREAMBLE, 0x01, 0x02, 0x03, 0x04, 0xFF]);
        });
        assert_frames(&data, &frames);
    }

    #[test]
    fn test_framing_stray_preamble_at_end() {
        let frames = frames();
        let k = N_FRAMES - 3;
        assert!(frames[k..].concat().len() < MAX_FRAME_LEN);
        let data = damage(&frames, k, |f| {
            f.splice(0..0, [PREAMBLE, 0x01, 0x02, 0x03, 0x04, 0xFF]);
        });
        assert_frames(&data, &frames);
    }

    #[test]
    fn test_framing_single_stray_preamble() {
        let frames = frames();
        let data = damage(&frames, K, |f| f.insert(0, PREAMBLE));
        assert_frames(&data, &frames);
    }

    #[test]
    fn test_framing_cut_off_last_frame() {
        let frames = frames();
        let data = frames.concat();
        assert_frames(&data[..data.len() - 3], &without(&frames, N_FRAMES - 1));
    }

    #[test]
    fn test_framing_stray_zero() {
        let frames = frames();
        let data = damage(&frames, K, |f| f.insert(0, 0x00));
        assert_frames(&data, &frames);
    }

    #[test]
    fn test_framing_garbage_run() {
        let frames = frames();
        let data = damage(&frames, K, |f| {
            f.splice(0..0, 1..=50);
        });
        assert_frames(&data, &frames);
    }

    #[test]
    fn test_framing_empty() {
        assert_frames(&[], &[]);
    }

    #[test]
    fn test_framing_only_garbage() {
        assert_frames(&[0x01, 0x02, PREAMBLE, 0x03, 0x04], &[]);
    }

    /// Valid frames of an unknown message type are returned like any other, whatever the length
    /// of their payload.
    #[test]
    fn test_framing_unknown_type() {
        let frames: Vec<_> = [0, 1, 31, 32, 255]
            .into_iter()
            .map(|len| {
                let msg = crate::messages::unknown::Unknown {
                    msg_id: Some(0xFEFD),
                    sender_id: Some(0x42),
                    payload: vec![0x07; len],
                };
                crate::to_vec(&msg).unwrap()
            })
            .collect();
        assert_frames(&frames.concat(), &frames);
    }

    /// A candidate with a wrong CRC gives one `CrcError` item from `Framer`, and the frames
    /// that follow are returned.
    #[test]
    fn test_framer_crc_error_item() {
        let frames = frames();
        let mut damaged = frames.clone();
        damaged[K][HEADER_LEN] ^= 0x01;
        let items: Vec<_> = iter_frames(Cursor::new(damaged.concat())).collect();
        assert_eq!(items.len(), N_FRAMES);
        for (i, item) in items.iter().enumerate() {
            match item {
                Err(Error::CrcError(e)) if i == K => assert_eq!(e.invalid_frame, damaged[K]),
                Ok(frame) if i != K => assert_eq!(frame.as_bytes(), frames[i]),
                _ => panic!("unexpected item {i}: {item:?}"),
            }
        }
    }

    /// The bytes that `sbp2json --error-handler to-invalid` writes for `data`, for each reader:
    /// the bytes of each frame, and the `invalid_frame` of each `CrcError`.
    fn to_invalid(data: &[u8]) -> Vec<(&'static str, Vec<u8>)> {
        let limit = data.len() + 1;
        let frame = |f: Result<Frame, Error>| match f {
            Ok(frame) => frame.as_bytes().to_vec(),
            Err(Error::CrcError(e)) => e.invalid_frame,
            Err(e) => panic!("unexpected error {e}"),
        };
        let message = |m: Result<Sbp, Error>| {
            crate::to_vec(&m.unwrap_or_else(|e| e.handle_parse_error())).unwrap()
        };
        let cursor = || Cursor::new(data.to_vec());
        #[allow(unused_mut)]
        let mut result = vec![
            (
                "iter_frames",
                iter_frames(cursor()).take(limit).flat_map(frame).collect(),
            ),
            (
                "iter_messages",
                iter_messages(cursor())
                    .take(limit)
                    .flat_map(message)
                    .collect(),
            ),
            (
                "iter_frames, one byte per read",
                iter_frames(ByteReader(cursor()))
                    .take(limit)
                    .flat_map(frame)
                    .collect(),
            ),
        ];
        #[cfg(feature = "async")]
        {
            use futures::{StreamExt, executor::block_on, io::Cursor};
            let cursor = || Cursor::new(data.to_vec());
            let frames = block_on(stream_frames(cursor()).take(limit).collect::<Vec<_>>());
            let messages = block_on(stream_messages(cursor()).take(limit).collect::<Vec<_>>());
            result.extend([
                (
                    "stream_frames",
                    frames.into_iter().flat_map(frame).collect(),
                ),
                (
                    "stream_messages",
                    messages.into_iter().flat_map(message).collect(),
                ),
            ]);
        }
        result
    }

    /// Asserts that `to-invalid` gives back exactly `data` with every reader.
    fn assert_to_invalid_exact(data: &[u8]) {
        for (reader, got) in to_invalid(data) {
            assert_eq!(got, data, "{reader}");
        }
    }

    /// A MSG_USER_DATA frame whose contents hold two preambles: the first starts a candidate
    /// of 8 bytes inside the frame, the second a candidate of 263 bytes.
    fn frame_with_preambles() -> Vec<u8> {
        let msg = crate::messages::user::MsgUserData {
            sender_id: Some(0x42),
            contents: vec![
                0x10, PREAMBLE, 0x11, 0x12, 0x13, 0x14, 0x00, 0x20, 0x21, 0x22, 0x23, PREAMBLE,
                0x31, 0x32, 0x33, 0x34, 0xFF, 0x40,
            ],
        };
        let frame = crate::to_vec(&msg).unwrap();
        assert_eq!(frame.iter().filter(|&&b| b == PREAMBLE).count(), 3);
        frame
    }

    /// The length byte of a candidate that starts `extra` bytes before frame `K`, such that its
    /// declared span covers at least two frames and ends where a later frame starts.
    fn length_to_later_frame(frames: &[Vec<u8>], extra: usize) -> u8 {
        let mut span = extra;
        let mut len = None;
        for (m, frame) in frames.iter().enumerate().skip(K) {
            if m > K + 1 && span - HEADER_LEN - CRC_LEN <= crate::MAX_PAYLOAD_LEN {
                len = Some((span - HEADER_LEN - CRC_LEN) as u8);
            }
            span += frame.len();
        }
        len.unwrap()
    }

    #[test]
    fn test_to_invalid_bad_crc() {
        let frames = frames();
        assert_to_invalid_exact(&damage(&frames, K, |f| f[HEADER_LEN] ^= 0x01));
    }

    /// The `CrcError`s of a bad frame with preambles inside it hold, in turn, the bytes from
    /// each preamble to the next one: together they hold the frame once.
    #[test]
    fn test_to_invalid_bad_crc_preambles_inside() {
        let frames = frames();
        let mut bad = frame_with_preambles();
        bad[HEADER_LEN] ^= 0x01;
        let data = [frames[..K].concat(), bad, frames[K..].concat()].concat();
        assert_to_invalid_exact(&data);
    }

    /// A length byte whose declared span ends where a later frame starts.
    #[test]
    fn test_to_invalid_length_to_later_frame() {
        let frames = frames();
        let len = length_to_later_frame(&frames, 0);
        assert_to_invalid_exact(&damage(&frames, K, |f| f[PAYLOAD_INDEX] = len));
    }

    /// A stray preamble whose declared span ends where a later frame starts.
    #[test]
    fn test_to_invalid_stray_preamble_to_later_frame() {
        let frames = frames();
        let len = length_to_later_frame(&frames, HEADER_LEN);
        let data = damage(&frames, K, |f| {
            f.splice(0..0, [PREAMBLE, 0x01, 0x02, 0x03, 0x04, len]);
        });
        assert_to_invalid_exact(&data);
    }

    /// A bad last frame with a preamble inside it whose candidate the end of the input cuts
    /// off.
    #[test]
    fn test_to_invalid_bad_last_frame_preambles_inside() {
        let frames = frames();
        let mut bad = frame_with_preambles();
        bad[HEADER_LEN] ^= 0x01;
        assert_to_invalid_exact(&[frames.concat(), bad].concat());
    }

    /// The first `CrcError` of a bad frame describes the frame, and holds its bytes up to the
    /// first preamble inside it.
    #[test]
    fn test_crc_error_fields() {
        let mut bad = frame_with_preambles();
        bad[HEADER_LEN] ^= 0x01;
        let next = frames()[0].clone();
        let mut items = iter_frames(Cursor::new([bad.clone(), next].concat()));
        let Some(Err(Error::CrcError(e))) = items.next() else {
            panic!("expecting a CrcError");
        };
        let inner = bad[1..].iter().position(|&b| b == PREAMBLE).unwrap() + 1;
        assert_eq!(e.msg_type, Some(0x0800));
        assert_eq!(e.sender_id, Some(0x42));
        assert_eq!(
            e.crc,
            Some(u16::from_le_bytes([bad[bad.len() - 2], bad[bad.len() - 1]]))
        );
        assert_eq!(e.invalid_frame, bad[..inner]);
    }

    /// The last frame cut off by the end of the input gives a `CrcError` without CRC.
    #[test]
    fn test_framer_cut_off_error_item() {
        let frames = frames();
        let data = frames.concat();
        let data = &data[..data.len() - 3];
        let items: Vec<_> = iter_frames(Cursor::new(data.to_vec())).collect();
        assert_eq!(items.len(), N_FRAMES);
        match &items[N_FRAMES - 1] {
            Err(Error::CrcError(e)) => {
                assert_eq!(e.crc, None);
                assert_eq!(
                    e.invalid_frame,
                    data[data.len() - frames[N_FRAMES - 1].len() + 3..]
                );
            }
            item => panic!("unexpected item {item:?}"),
        }
    }

    /// A byte inserted into a frame: the CRC byte after the declared span of the frame is in
    /// the `CrcError` too.
    #[test]
    fn test_to_invalid_inserted_byte() {
        let frames = frames();
        assert_to_invalid_exact(&damage(&frames, K, |f| f.insert(HEADER_LEN, 0x01)));
    }

    /// A bad candidate waits for the next preamble, up to `MAX_FRAME_LEN` bytes or the end of
    /// the input, to know which bytes its `CrcError` holds.
    #[test]
    fn test_crc_error_waits_for_next_preamble() {
        let mut bad = frames()[1].clone();
        bad[HEADER_LEN] ^= 0x01;
        let crc_error = |res: Result<Option<Frame>, Error>| match res {
            Err(Error::CrcError(e)) => e.invalid_frame,
            other => panic!("expecting a CrcError, got {other:?}"),
        };

        let mut buf = BytesMut::from(&bad[..]);
        let mut framer = FramerImpl::default();
        assert!(framer.decode(&mut buf).unwrap().is_none());
        assert_eq!(buf.len(), bad.len());
        buf.put_slice(&[0x01, PREAMBLE]);
        assert_eq!(
            crc_error(framer.decode(&mut buf)),
            [&bad[..], &[0x01]].concat()
        );
        assert_eq!(&buf[..], [PREAMBLE]);

        let mut buf = BytesMut::from(&bad[..]);
        assert_eq!(crc_error(FramerImpl::default().decode_eof(&mut buf)), bad);
        assert!(buf.is_empty());

        let mut buf = BytesMut::from(&bad[..]);
        buf.put_bytes(0, MAX_FRAME_LEN);
        let invalid_frame = crc_error(FramerImpl::default().decode(&mut buf));
        assert_eq!(invalid_frame.len(), MAX_FRAME_LEN);
        assert_eq!(buf.len(), bad.len());
    }

    /// A frame inside the span of a bad frame is returned, and the bytes of the bad frame after
    /// it give a `CrcError` without candidate fields.
    #[test]
    fn test_frame_inside_bad_frame() {
        let frames = frames();
        // `55 00 00 00 00 00 00 00` is a valid frame: type 0, length 0, CRC 0.
        let msg = crate::messages::user::MsgUserData {
            sender_id: Some(0x42),
            contents: vec![0x10, PREAMBLE, 0, 0, 0, 0, 0, 0, 0, 0x20, 0x21, 0x22],
        };
        let mut bad = crate::to_vec(&msg).unwrap();
        bad[HEADER_LEN] ^= 0x01;
        let data = [frames[..K].concat(), bad.clone(), frames[K..].concat()].concat();
        assert_to_invalid_exact(&data);

        let items: Vec<_> = iter_frames(Cursor::new(data)).collect();
        let inner = HEADER_LEN + 1;
        let zero_frame = &bad[inner..inner + 8];
        match &items[K..K + 3] {
            [
                Err(Error::CrcError(first)),
                Ok(frame),
                Err(Error::CrcError(rest)),
            ] => {
                assert_eq!(first.invalid_frame, bad[..inner]);
                assert_eq!(frame.as_bytes(), zero_frame);
                assert_eq!(
                    (rest.msg_type, rest.sender_id, rest.crc),
                    (None, None, None)
                );
                assert_eq!(rest.invalid_frame, bad[inner + 8..]);
            }
            other => panic!("unexpected items {other:?}"),
        }
    }
}
