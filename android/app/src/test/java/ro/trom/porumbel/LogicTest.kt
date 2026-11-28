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
    @Test fun beacon() {
        assertEquals(Pair("abc", 8750), Logic.parseBeacon("PORUMBEL1 abc 8750\n"))
        assertNull(Logic.parseBeacon("PORUMBEL2 abc 8750"))
        assertNull(Logic.parseBeacon("PORUMBEL1 abc 99999"))
    }
    @Test fun photos() {
        assertTrue(Logic.isPhoto("IMG_1.JPG")); assertFalse(Logic.isPhoto(".pending-1.jpg")); assertFalse(Logic.isPhoto("a.mp4"))
    }
    @Test fun encode() { assertEquals("a%20b.jpg", Logic.encodeName("a b.jpg")) }
}
