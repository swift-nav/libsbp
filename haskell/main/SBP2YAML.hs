{-# LANGUAGE NoImplicitPrelude #-}

-- |
-- Module:      SBP2YAML
-- Copyright:   Copyright (C) 2015-2021 Swift Navigation, Inc.
-- License:     MIT
-- Contact:     https://support.swiftnav.com
-- Stability:   experimental
-- Portability: portable
--
-- SBP to YAML tool - reads SBP binary from stdin and sends SBP YAML
-- to stdout.

import BasicPrelude                      hiding (map)
import Control.Monad.Trans.Resource
import Data.Conduit
import Data.Conduit.Binary
import Data.Conduit.List
import Data.Yaml
import SwiftNav.SBP
import System.IO

main :: IO ()
main =
  runResourceT $
    sourceHandle stdin
      =$= decodeSBPStream await yield
      =$= map (encode :: SBPMsg -> ByteString)
      $$  sinkHandle stdout
