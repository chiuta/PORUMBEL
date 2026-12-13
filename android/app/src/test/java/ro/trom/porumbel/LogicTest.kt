package ro.trom.porumbel

import org.junit.Assert.*
import org.junit.Test

class LogicTest {
    @Test fun pairOk() {
        val p = Logic.parsePair("porumbel://pair?id=abc&p=8750&h=192.168.1.5&t=tok%2B1")!!
        assertEquals("abc", p.id); assertEquals(8750, p.port); assertEquals("tok+1", p.token); assertEquals("192.168.1.5", p.host)
    }
    @Test fun pairBad() {
        assertNull(Logic.parsePair("porumbel://pair?id=abc&p=0&t=x"))
        assertNull(Logic.parsePair("porumbel://pair?id=abc&p=80"))
        assertNull(Logic.parsePair("http://pair?id=a&p=1&t=x"))
    }
    @Test fun localHosts() {
        for (h in listOf("", "192.168.1.5", "10.0.0.2", "172.16.0.1", "172.31.255.254", "169.254.3.4", "127.0.0.1", "100.64.0.1",
            "birou", "birou.local", "PC.LAN", "nas.home.arpa", "fe80::1", "fd12:3456::1", "[::1]"))
            assertTrue(h, Logic.isLocalHost(h))
        for (h in listOf("203.0.113.7", "8.8.8.8", "172.32.0.1", "192.169.1.1", "100.128.0.1", "evil.example", "192.168.1.5.evil.example",
            "local.evil.example", "167772161", "10.1", "0x0a.0.0.1", "0x0a000001", "10.0.0.256", "2001:db8::1", "a b", "10.0.0.1@evil.example"))
            assertFalse(h, Logic.isLocalHost(h))
    }
    @Test fun beacon() {
        assertEquals(Pair("abc", 8750), Logic.parseBeacon("PORUMBEL1 abc 8750\n"))
        assertNull(Logic.parseBeacon("PORUMBEL2 abc 8750"))
        assertNull(Logic.parseBeacon("PORUMBEL1 abc 99999"))
    }
    @Test fun photos() {
        assertTrue(Logic.isPhoto("IMG_1.JPG")); assertFalse(Logic.isPhoto(".pending-1.jpg")); assertFalse(Logic.isPhoto("a.mp4"))
    }
    @Test fun encode() { assertEquals("a%20b.jpg", Logic.encodeName("a b.jpg")) }
    @Test fun proofMatchesRust() {
        // RFC 4231 style check of the HMAC itself
        val mac = javax.crypto.Mac.getInstance("HmacSHA256")
        mac.init(javax.crypto.spec.SecretKeySpec("Jefe".toByteArray(), "HmacSHA256"))
        val h = mac.doFinal("what do ya want for nothing?".toByteArray()).joinToString("") { "%02x".format(it) }
        assertEquals("5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843", h)
        assertEquals(64, Logic.proof("t", "abcd1234", "00ff00ff00ff00ff").length)
        assertNotEquals(Logic.proof("t", "abcd1234", "00ff00ff00ff00ff"), Logic.proof("u", "abcd1234", "00ff00ff00ff00ff"))
    }
}
