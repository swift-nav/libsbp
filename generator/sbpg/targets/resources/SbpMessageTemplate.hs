{-# OPTIONS_GHC -fno-warn-unused-imports #-}
{-# LANGUAGE NoImplicitPrelude           #-}
{-# LANGUAGE TemplateHaskell             #-}
{-# LANGUAGE RecordWildCards             #-}
{-# LANGUAGE OverloadedStrings           #-}

-- |
-- Module:      SwiftNav.SBP.Msg
-- Copyright:   Copyright (C) 2015-2021 Swift Navigation, Inc.
-- License:     MIT
-- Contact:     https://support.swiftnav.com
-- Stability:   experimental
-- Portability: portable
--
-- SBP message containers.

module SwiftNav.SBP.Msg
  ( module SwiftNav.SBP.Msg
  ) where

import BasicPrelude
import Control.Lens
import Data.Aeson               hiding (decode)
import Data.Aeson.Lens
import Data.Binary
import Data.Binary.Get          (Decoder (..), lookAheadE, pushChunk, pushEndOfInput, runGetIncremental)
import qualified Data.ByteString as BS
import Data.ByteString.Lazy     hiding (ByteString)
((*- for m in modules *))
import (((m)))
((*- endfor *))
import SwiftNav.SBP.Types

((* for m in msgs *))
((*- if loop.first *))
-- | An SBP message ADT composed of all defined SBP messages.
--
-- Includes SBPMsgUnknown for valid SBP messages with undefined message
-- types and SBPMsgBadCRC for SBP messages with invalid CRC checksums.
data SBPMsg =
     SBP(((m.identifier | hs_to_data))) (((m.identifier | hs_to_data))) Msg
((*- else *))
   | SBP(((m.identifier | hs_to_data))) (((m.identifier | hs_to_data))) Msg
((*- endif *))
((*- if loop.last *))
   | SBPMsgBadCrc Msg
   | SBPMsgUnknown Msg
  deriving ( Show, Read, Eq )
((*- endif *))
((*- endfor *))

$(makePrisms ''SBPMsg)

instance Binary SBPMsg where
  -- A candidate frame with a bad CRC consumes only its preamble, so the
  -- next 'get' resumes the search at the byte after it.
  get = do
    preamble <- getWord8
    if preamble /= msgSBPPreamble then get else
      either SBPMsgBadCrc decoder <$> lookAheadE candidate where
        candidate = do
          m <- get
          pure $ if checkCrc m == _msgSBPCrc m then Right m else Left m
        decoder m@Msg {..}
          ((*- for m in msgs *))
          | _msgSBPType == (((m.identifier | hs_to_global))) = SBP(((m.identifier | hs_to_data))) (decode (fromStrict (unBytes _msgSBPPayload))) m
          ((*- endfor *))
          | otherwise = SBPMsgUnknown m

  put sm = do
    putWord8 msgSBPPreamble
    encoder sm where
      ((*- for m in msgs *))
      encoder (SBP(((m.identifier | hs_to_data))) _ m) = put m
      ((*- endfor *))
      encoder (SBPMsgUnknown m) = put m
      encoder (SBPMsgBadCrc m) = put m

-- | Decode the SBP messages with a correct CRC from a stream of bytes.
--
-- @next@ returns the next chunk of input, or 'Nothing' at the end of
-- input, and @emit@ receives each message. Bytes outside valid frames
-- are dropped. When a candidate frame has a bad CRC, or is cut off at
-- the end of input, the search for the next frame resumes at the byte
-- after its preamble. With conduit, @decodeSBPStream await yield@ is a
-- conduit from bytes to messages.
decodeSBPStream :: Monad m => m (Maybe ByteString) -> (SBPMsg -> m ()) -> m ()
decodeSBPStream next emit = go mempty
  where
    go input = case runGetIncremental get `pushChunk` input of
      Done rest _ sm -> keep sm >> go rest
      _              -> next >>= maybe (end input) (go . (BS.dropWhile (/= msgSBPPreamble) input <>))
    end input = case pushEndOfInput (runGetIncremental get `pushChunk` input) of
      Done rest _ sm -> keep sm >> end rest
      _              -> maybe (pure ()) (end . snd) (BS.uncons (BS.dropWhile (/= msgSBPPreamble) input))
    keep (SBPMsgBadCrc _) = pure ()
    keep sm               = emit sm

instance FromJSON SBPMsg where
  parseJSON obj@(Object o) = do
    msgType <- o .: "msg_type"
    payload <- o .: "payload"
    decoder msgType payload where
      decoder msgType payload
((*- for m in msgs *))
        | msgType == (((m.identifier | hs_to_global))) = SBP(((m.identifier | hs_to_data))) <$> pure (decode (fromStrict (unBytes payload))) <*> parseJSON obj
((*- endfor *))
        | otherwise = SBPMsgUnknown <$> parseJSON obj
  parseJSON _ = mzero

(<<>>) :: Value -> Value -> Value
(<<>>) a b = fromMaybe Null $ do
  a' <- preview _Object a
  b' <- preview _Object b
  pure $ review _Object $ a' <> b'

instance ToJSON SBPMsg where
((*- for m in msgs *))
  ((*- if m.fields *))
  toJSON (SBP(((m.identifier | hs_to_data))) n m) = toJSON n <<>> toJSON m
  ((*- else *))
  toJSON (SBP(((m.identifier | hs_to_data))) _ m) = toJSON m
  ((*- endif *))
((*- endfor *))
  toJSON (SBPMsgBadCrc m) = toJSON m
  toJSON (SBPMsgUnknown m) = toJSON m

instance HasMsg SBPMsg where
((*- for m in msgs *))
  msg f (SBP(((m.identifier | hs_to_data))) n m) = SBP(((m.identifier | hs_to_data))) n <$> f m
((*- endfor *))
  msg f (SBPMsgUnknown m) = SBPMsgUnknown <$> f m
  msg f (SBPMsgBadCrc m) = SBPMsgBadCrc <$> f m
