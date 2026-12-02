/* Copyright (C) 2015-2022 Swift Navigation Inc.
 * Contact: https://support.swiftnav.com
 *
 * This source is subject to the license found in the file 'LICENSE' which must
 * be distributed together with this source. All other rights reserved.
 *
 * THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
 * EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
 * WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.
 */
package com.swiftnav.sbp.client;


import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;

import com.swiftnav.sbp.SBPMessage;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import org.junit.Test;

/**
 * Framing of damaged SBP streams. Frame i of the test stream has sender i + 1, so the tests compare
 * the senders of the messages that the framer returns.
 */
public class SBPFramerTest {

    private static final int MSG_USER_DATA = 0x0800;
    /** A message type that the message table does not know. */
    private static final int UNKNOWN_TYPE = 0x7A7A;

    private static final int[] PAYLOAD_LENGTHS = {4, 34, 0, 60, 17, 100, 9, 45, 22, 30, 11, 40};
    /** Index of the frame that the tests damage, or insert bytes before. */
    private static final int K = 4;

    private static final byte[] STRAY_PREAMBLE = {0x55, 0x01, 0x02, 0x03, 0x04, (byte) 0xFF};

    private static byte[] frame(int type, int sender, byte[] payload) {
        byte[] f = new byte[6 + payload.length + 2];
        f[0] = 0x55;
        f[1] = (byte) type;
        f[2] = (byte) (type >> 8);
        f[3] = (byte) sender;
        f[4] = (byte) (sender >> 8);
        f[5] = (byte) payload.length;
        System.arraycopy(payload, 0, f, 6, payload.length);
        int crc = CRC16.crc16(Arrays.copyOfRange(f, 1, 6 + payload.length));
        f[6 + payload.length] = (byte) crc;
        f[7 + payload.length] = (byte) (crc >> 8);
        return f;
    }

    private static byte[] payload(int sender) {
        byte[] p = new byte[PAYLOAD_LENGTHS[sender - 1]];
        for (int j = 0; j < p.length; j++) {
            p[j] = (byte) (sender * 7 + j);
            if (p[j] == 0x55) {
                p[j] = 0x56;
            }
        }
        return p;
    }

    private static List<byte[]> frames() {
        List<byte[]> frames = new ArrayList<>();
        for (int sender = 1; sender <= PAYLOAD_LENGTHS.length; sender++) {
            int type = sender == 3 ? UNKNOWN_TYPE : MSG_USER_DATA;
            frames.add(frame(type, sender, payload(sender)));
        }
        return frames;
    }

    private static byte[] join(List<byte[]> parts) {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        for (byte[] p : parts) {
            out.write(p, 0, p.length);
        }
        return out.toByteArray();
    }

    /** The frames, with extra bytes inserted before frame k. */
    private static byte[] insertBefore(int k, byte[] extra) {
        List<byte[]> parts = frames();
        parts.add(k, extra);
        return join(parts);
    }

    /** The frames, with frame k replaced by a copy where one byte is set to a value. */
    private static byte[] withByte(int k, int index, int value) {
        List<byte[]> parts = frames();
        byte[] damaged = parts.get(k).clone();
        damaged[index] = (byte) value;
        parts.set(k, damaged);
        return join(parts);
    }

    /** A driver that serves the bytes and throws IOException at the end of input. */
    private static SBPDriver driver(final byte[] data) {
        return new SBPDriver() {
            private int pos = 0;

            @Override
            public byte[] read(int len) throws IOException {
                if (pos + len > data.length) {
                    throw new IOException("end of input");
                }
                byte[] out = Arrays.copyOfRange(data, pos, pos + len);
                pos += len;
                return out;
            }

            @Override
            public void write(byte[] bytes) {}
        };
    }

    private static List<Integer> senders(byte[] data) {
        List<Integer> out = new ArrayList<>();
        for (SBPMessage msg : new SBPFramer(driver(data))) {
            out.add(msg.sender);
        }
        return out;
    }

    private static List<Integer> sendersExcept(Integer... dropped) {
        List<Integer> out = new ArrayList<>();
        for (int sender = 1; sender <= PAYLOAD_LENGTHS.length; sender++) {
            if (!Arrays.asList(dropped).contains(sender)) {
                out.add(sender);
            }
        }
        return out;
    }

    @Test
    public void clean() {
        List<byte[]> frames = frames();
        SBPFramer framer = new SBPFramer(driver(join(frames)));
        for (byte[] f : frames) {
            SBPMessage msg = framer.next();
            assertEquals((f[1] & 0xff) | (f[2] & 0xff) << 8, msg.type);
            assertEquals((f[3] & 0xff) | (f[4] & 0xff) << 8, msg.sender);
            assertArrayEquals(Arrays.copyOfRange(f, 6, f.length - 2), msg.getPayload());
        }
        assertFalse(framer.hasNext());
    }

    @Test
    public void badCrc() {
        assertEquals(sendersExcept(K + 1), senders(withByte(K, 6, frames().get(K)[6] ^ 0xFF)));
    }

    @Test
    public void lengthTooLong() {
        assertEquals(sendersExcept(K + 1), senders(withByte(K, 5, 0xFF)));
    }

    @Test
    public void lengthTooShort() {
        assertEquals(sendersExcept(K + 1), senders(withByte(K, 5, 1)));
    }

    @Test
    public void strayPreamble() {
        assertEquals(sendersExcept(), senders(insertBefore(K, STRAY_PREAMBLE)));
    }

    @Test
    public void strayPreambleAtEnd() {
        // The last three frames are shorter than the 263 bytes that the stray preamble declares.
        assertEquals(
                sendersExcept(), senders(insertBefore(PAYLOAD_LENGTHS.length - 3, STRAY_PREAMBLE)));
    }

    @Test
    public void singleStrayPreamble() {
        assertEquals(sendersExcept(), senders(insertBefore(K, new byte[] {0x55})));
    }

    @Test
    public void cutOffLastFrame() {
        byte[] data = join(frames());
        assertEquals(
                sendersExcept(PAYLOAD_LENGTHS.length),
                senders(Arrays.copyOf(data, data.length - 3)));
    }

    @Test
    public void strayZero() {
        assertEquals(sendersExcept(), senders(insertBefore(K, new byte[] {0x00})));
    }

    @Test
    public void garbageRun() {
        assertEquals(sendersExcept(), senders(insertBefore(K, garbage())));
    }

    @Test
    public void empty() {
        assertEquals(new ArrayList<Integer>(), senders(new byte[0]));
    }

    @Test
    public void onlyGarbage() {
        assertEquals(new ArrayList<Integer>(), senders(garbage()));
    }

    /** The framer returns a frame without reading past its end, so it does not block a link. */
    @Test
    public void noReadPastFrame() {
        byte[] f = frames().get(0);
        final byte[] data = new byte[f.length + 1];
        data[0] = 0x55;
        System.arraycopy(f, 0, data, 1, f.length);
        SBPDriver strict =
                new SBPDriver() {
                    private int pos = 0;

                    @Override
                    public byte[] read(int len) {
                        if (pos + len > data.length) {
                            throw new AssertionError("read past the end of the frame");
                        }
                        byte[] out = Arrays.copyOfRange(data, pos, pos + len);
                        pos += len;
                        return out;
                    }

                    @Override
                    public void write(byte[] bytes) {}
                };
        assertEquals(1, new SBPFramer(strict).next().sender);
    }

    /** 50 bytes that are not a preamble. */
    private static byte[] garbage() {
        byte[] g = new byte[50];
        for (int i = 0; i < g.length; i++) {
            g[i] = (byte) (i * 37 + 11);
            if (g[i] == 0x55) {
                g[i] = 0x54;
            }
        }
        return g;
    }
}
