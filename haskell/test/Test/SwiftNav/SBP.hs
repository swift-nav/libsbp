{-# LANGUAGE NoImplicitPrelude #-}
{-# LANGUAGE OverloadedStrings #-}

module Test.SwiftNav.SBP
  ( tests
  ) where

import           BasicPrelude
import           Control.Monad.State.Strict (State, execState, modify, state)
import           Data.Binary                (encode, get)
import           Data.Binary.Get            (runGetOrFail)
import qualified Data.ByteString            as BS
import qualified Data.ByteString.Lazy       as BL
import qualified Data.List                  as L
import           Data.Word
import           SwiftNav.SBP
import           Test.Tasty
import           Test.Tasty.HUnit

-- | A valid frame with the given message type, sender and payload.
frame :: Word16 -> Word16 -> ByteString -> ByteString
frame msgType sender payload = BL.toStrict (encode (SBPMsgUnknown m))
  where
    m0 = Msg msgType sender (fromIntegral (BS.length payload)) (Bytes payload) 0
    m  = m0 { _msgSBPCrc = checkCrc m0 }

-- | A payload of n bytes. Some of the bytes are 0x55.
payloadOf :: Int -> Int -> ByteString
payloadOf seed n = BS.pack [fromIntegral (seed * 31 + j * 7) | j <- [1 .. n]]

-- | Valid frames of known and unknown message types. Frame 2 has 254
-- bytes after it, so a 255-byte candidate that starts at or before it
-- is complete. The last 3 frames have 64 bytes in total.
frames :: [ByteString]
frames =
  [ frame 0x0102 0x1234 (payloadOf 0 11)
  , frame 0x020A 0x1234 (payloadOf 1 34)
  , frame 0x0401 0x0042 (payloadOf 2 60)
  , frame 0x1234 0x5555 (payloadOf 3 3)
  , frame 0x004A 0x1234 (payloadOf 4 100)
  , frame 0xFFFF 0x0042 (payloadOf 5 0)
  , frame 0x0201 0x1234 (payloadOf 6 55)
  , frame 0x0102 0x1234 (payloadOf 7 20)
  , frame 0x0208 0x1234 (payloadOf 8 8)
  , frame 0x0103 0x1234 (payloadOf 9 12)
  ]

-- | The frame that the single-frame cases change.
k :: Int
k = 2

setByte :: Int -> Word8 -> ByteString -> ByteString
setByte i b f = BS.take i f <> BS.singleton b <> BS.drop (i + 1) f

flipByte :: Int -> ByteString -> ByteString
flipByte i f = setByte i (255 - BS.index f i) f

-- | All frames, with frame k changed by f.
changeFrame :: (ByteString -> ByteString) -> ByteString
changeFrame f = mconcat [if i == k then f x else x | (i, x) <- zip [0 ..] frames]

-- | All frames, with bytes inserted before frame i.
insertBefore :: Int -> ByteString -> ByteString
insertBefore i bytes = mconcat (L.take i frames) <> bytes <> mconcat (L.drop i frames)

-- | All frames except frame k.
withoutFrame :: [ByteString]
withoutFrame = [x | (i, x) <- zip [0 ..] frames, i /= k]

-- | A preamble and a header that declares a 255-byte payload.
strayPreamble :: ByteString
strayPreamble = BS.pack [0x55, 0x01, 0x02, 0x03, 0x04, 0xFF]

garbage :: ByteString
garbage = BS.pack (L.take 50 (filter (/= 0x55) [0 ..]))

-- | Name, input and the frames that a reader must return.
cases :: [(TestName, ByteString, [ByteString])]
cases =
  [ ("clean", mconcat frames, frames)
  , ("bad_crc", changeFrame (flipByte 8), withoutFrame)
  , ("length_too_long", changeFrame (setByte 5 0xFF), withoutFrame)
  , ("length_too_short", changeFrame (setByte 5 1), withoutFrame)
  , ("stray_preamble", insertBefore k strayPreamble, frames)
  , ("stray_preamble_at_end", insertBefore (length frames - 3) strayPreamble, frames)
  , ("single_stray_preamble", insertBefore k (BS.singleton 0x55), frames)
  , ("cut_off_last_frame", BS.take (BS.length (mconcat frames) - 3) (mconcat frames), L.take (length frames - 1) frames)
  , ("stray_zero", insertBefore k (BS.singleton 0), frames)
  , ("garbage_run", insertBefore k garbage, frames)
  , ("empty", BS.empty, [])
  , ("only_garbage", garbage, [])
  ]

chunksOf :: Int -> ByteString -> [ByteString]
chunksOf n bytes
  | BS.null bytes = []
  | otherwise     = BS.take n bytes : chunksOf n (BS.drop n bytes)

-- | Ways to split the input into chunks.
chunkings :: [(TestName, ByteString -> [ByteString])]
chunkings =
  [ ("one chunk", pure)
  , ("1-byte chunks", chunksOf 1)
  , ("7-byte chunks", chunksOf 7)
  ]

-- | Run 'decodeSBPStream' on the chunks and encode each message again.
decodeChunks :: [ByteString] -> [ByteString]
decodeChunks chunks = L.reverse $ snd $ execState (decodeSBPStream next emit) (chunks, [])
  where
    next :: State ([ByteString], [ByteString]) (Maybe ByteString)
    next = state $ \(cs, out) -> case cs of
      []       -> (Nothing, ([], out))
      c : rest -> (Just c, (rest, out))
    emit :: SBPMsg -> State ([ByteString], [ByteString]) ()
    emit sm = modify $ \(cs, out) -> (cs, BL.toStrict (encode sm) : out)

testDecodeSBPStream :: TestTree
testDecodeSBPStream =
  testGroup "decodeSBPStream"
    [ testCase (name <> ", " <> chunking) $ decodeChunks (split input) @?= expected
    | (name, input, expected) <- cases
    , (chunking, split) <- chunkings
    ]

testGetBadCrc :: TestTree
testGetBadCrc = testCase "get consumes only the preamble of a frame with a bad CRC" $
  result @?= Right (1, True)
  where
    input  = BL.fromStrict (flipByte 8 (frames L.!! 0) <> frames L.!! 1)
    result = case runGetOrFail get input of
      Left (_, _, e)   -> Left e
      Right (_, n, sm) -> Right (n, isBadCrc sm)
    isBadCrc (SBPMsgBadCrc _) = True
    isBadCrc _                = False

tests :: TestTree
tests =
  testGroup "SBP stream tests"
    [ testGetBadCrc
    , testDecodeSBPStream
    ]
