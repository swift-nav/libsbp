/**
 * Copyright (C) 2026 Swift Navigation Inc.
 * Contact: Swift Navigation <dev@swift-nav.com>
 * This source is subject to the license found in the file 'LICENSE' which must
 * be distributed together with this source. All other rights reserved.
 *
 * THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
 * EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
 * WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.
 */

// Framing of damaged SBP streams by dispatch(). Frame i of the test stream has sender i + 1,
// so the tests compare the senders of the frames that dispatch() returns.

var assert = require('assert');
var path = require('path');
var execFile = require('child_process').execFile;
var Readable = require('stream').Readable;
var sbpPath = path.resolve(__dirname, '../sbp/');
var sbp = require(sbpPath);

var MSG_USER_DATA = 0x0800;
var MSG_FWD = 0x0402;
var PAYLOAD_LENGTHS = [4, 34, 0, 60, 17, 100, 9, 45, 22, 30, 11, 40];
// Senders of the MSG_FWD frames. The other frames are MSG_USER_DATA.
var FWD_SENDERS = [2, 5, 9];
// Index of the frame that the tests damage, or insert bytes before.
var K = 4;
// A preamble and a header that declares a 255-byte payload.
var STRAY_PREAMBLE = Buffer.from([0x55, 0x01, 0x02, 0x03, 0x04, 0xff]);
// The whitelist accepts only MSG_USER_DATA, so it rejects MSG_FWD and the stray headers.
var WHITELIST = [MSG_USER_DATA];

function frame (type, sender, payload) {
  var f = Buffer.alloc(8 + payload.length);
  f.writeUInt8(0x55, 0);
  f.writeUInt16LE(type, 1);
  f.writeUInt16LE(sender, 3);
  f.writeUInt8(payload.length, 5);
  payload.copy(f, 6);
  f.writeUInt16LE(sbp.crc16(f.slice(1, 6 + payload.length)), 6 + payload.length);
  return f;
}

function frames () {
  return PAYLOAD_LENGTHS.map(function (length, i) {
    var sender = i + 1;
    var payload = Buffer.alloc(length);
    for (var j = 0; j < length; j++) {
      payload[j] = (sender * 7 + j) & 0xff;
      if (payload[j] === 0x55) {
        payload[j] = 0x56;
      }
    }
    var type = FWD_SENDERS.indexOf(sender) === -1 ? MSG_USER_DATA : MSG_FWD;
    return frame(type, sender, payload);
  });
}

// The frames, with extra bytes inserted before frame k.
function insertBefore (k, extra) {
  var parts = frames();
  parts.splice(k, 0, extra);
  return Buffer.concat(parts);
}

// The frames, with frame k replaced by a copy where one byte is set to a value.
function withByte (k, index, value) {
  var parts = frames();
  parts[k] = Buffer.from(parts[k]);
  parts[k][index] = value;
  return Buffer.concat(parts);
}

// All senders except the given ones.
function sendersExcept () {
  var dropped = Array.prototype.slice.call(arguments);
  return PAYLOAD_LENGTHS.map(function (_, i) { return i + 1; }).filter(function (sender) {
    return dropped.indexOf(sender) === -1;
  });
}

// 50 bytes that are not a preamble.
var GARBAGE = Buffer.alloc(50);
for (var n = 0; n < GARBAGE.length; n++) {
  GARBAGE[n] = (n * 37 + 11) & 0xff;
  if (GARBAGE[n] === 0x55) {
    GARBAGE[n] = 0x54;
  }
}

var CLEAN = Buffer.concat(frames());

// Name: [input, senders of the frames that a reader returns].
var CASES = {
  clean: [CLEAN, sendersExcept()],
  bad_crc: [withByte(K, 6, frames()[K][6] ^ 0xff), sendersExcept(K + 1)],
  length_too_long: [withByte(K, 5, 0xff), sendersExcept(K + 1)],
  length_too_short: [withByte(K, 5, 1), sendersExcept(K + 1)],
  stray_preamble: [insertBefore(K, STRAY_PREAMBLE), sendersExcept()],
  // The last three frames are shorter than the 263 bytes that the stray preamble declares.
  stray_preamble_at_end: [insertBefore(PAYLOAD_LENGTHS.length - 3, STRAY_PREAMBLE), sendersExcept()],
  single_stray_preamble: [insertBefore(K, Buffer.from([0x55])), sendersExcept()],
  cut_off_last_frame: [CLEAN.slice(0, CLEAN.length - 3), sendersExcept(PAYLOAD_LENGTHS.length)],
  stray_zero: [insertBefore(K, Buffer.from([0x00])), sendersExcept()],
  garbage_run: [insertBefore(K, GARBAGE), sendersExcept()],
  empty: [Buffer.alloc(0), []],
  only_garbage: [GARBAGE, []]
};

function whitelisted (senders) {
  return senders.filter(function (sender) { return FWD_SENDERS.indexOf(sender) === -1; });
}

// A stream that supplies the data in chunks of chunkSize bytes, then ends.
function streamOf (data, chunkSize) {
  var rs = new Readable({ read: function () {} });
  for (var i = 0; i < data.length; i += chunkSize) {
    rs.push(data.slice(i, i + chunkSize));
  }
  rs.push(null);
  return rs;
}

// Calls back with the senders of the frames that dispatch() returns before the 'end' listeners
// that are added after dispatch() run.
function dispatchedSenders (data, chunkSize, whitelist, cb) {
  var senders = [];
  var rs = streamOf(data, chunkSize);
  sbp.dispatch(rs, whitelist, function (err, msg) {
    assert.equal(err, null);
    senders.push(msg.sbp.sender);
  });
  rs.on('end', function () {
    cb(senders);
  });
}

describe('dispatcher framing of damaged streams', function () {
  Object.keys(CASES).forEach(function (name) {
    var data = CASES[name][0];
    var expected = CASES[name][1];

    [data.length || 1, 7].forEach(function (chunkSize) {
      it('should dispatch the good frames of ' + name + ', ' + chunkSize + '-byte chunks', function (done) {
        dispatchedSenders(data, chunkSize, undefined, function (senders) {
          assert.deepEqual(senders, expected);
          done();
        });
      });

      it('should dispatch the good frames of ' + name + ', ' + chunkSize + '-byte chunks, with a whitelist', function (done) {
        dispatchedSenders(data, chunkSize, WHITELIST, function (senders) {
          assert.deepEqual(senders, whitelisted(expected));
          done();
        });
      });
    });
  });
});

// Runs dispatch() in a child process that exits only when dispatch() stops scheduling work.
var EXIT_SCRIPT = [
  "var Readable = require('stream').Readable;",
  'var dispatch = require(process.argv[1]).dispatch;',
  "var whitelist = process.argv[3] === 'whitelist' ? [" + MSG_USER_DATA + '] : undefined;',
  'var rs = new Readable({ read: function () {} });',
  'var n = 0;',
  'dispatch(rs, whitelist, function () { n++; });',
  "rs.push(Buffer.from(process.argv[2], 'hex'));",
  'rs.push(null);',
  "process.on('exit', function () { console.log(n); });"
].join('\n');

describe('dispatcher at the end of input', function () {
  this.timeout(10000);

  ['cut_off_last_frame', 'only_garbage', 'stray_preamble_at_end'].forEach(function (name) {
    ['all', 'whitelist'].forEach(function (mode) {
      it('should let node exit after ' + name + ' (' + mode + ')', function (done) {
        var data = CASES[name][0];
        var expected = mode === 'all' ? CASES[name][1] : whitelisted(CASES[name][1]);
        var args = ['-e', EXIT_SCRIPT, sbpPath, data.toString('hex'), mode];
        execFile(process.execPath, args, { timeout: 5000 }, function (err, stdout) {
          assert.ok(!(err && err.killed), 'node did not exit within 5 s');
          assert.ifError(err);
          assert.equal(Number(stdout.trim()), expected.length);
          done();
        });
      });
    });
  });
});
