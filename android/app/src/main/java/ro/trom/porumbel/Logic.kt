package ro.trom.porumbel

import java.net.URLDecoder

/** Pure logic, unit-tested on the JVM. */
data class Pairing(val id: String, val host: String, val port: Int, val token: String)

object Logic {
    /** porumbel://pair?id=..&h=..&p=..&t=.. */
    fun parsePair(uri: String): Pairing? {
        val rest = uri.removePrefix("porumbel://pair")
        if (rest == uri || !rest.startsWith("?")) return null
        val q = HashMap<String, String>()
        for (kv in rest.substring(1).split('&')) {
            val i = kv.indexOf('=')
            if (i <= 0) continue
            q[kv.substring(0, i)] = URLDecoder.decode(kv.substring(i + 1), "UTF-8")
        }
        val port = q["p"]?.toIntOrNull() ?: return null
        val id = q["id"] ?: return null
        val token = q["t"] ?: return null
        if (port !in 1..65535 || id.isEmpty() || token.isEmpty()) return null
        return Pairing(id, q["h"] ?: "", port, token)
    }

    /**
     * Is [host] on the local network? True for an empty host (the computer is then found by its beacon), a private,
     * link-local, loopback or carrier-grade-NAT address, a single-label name and names ending in .local/.lan/.home.arpa.
     * A pairing link can come from any web page, so anything else is shown to the user with a warning.
     */
    fun isLocalHost(host: String): Boolean {
        val h = host.trim().trim('[', ']').lowercase()
        if (h.isEmpty()) return true
        if (h.contains(':')) return h == "::1" || h.startsWith("fe8") || h.startsWith("fe9") || h.startsWith("fea") ||
            h.startsWith("feb") || h.startsWith("fc") || h.startsWith("fd")
        val p = h.split('.')
        if (p.all { it.isNotEmpty() && it.all { c -> c in '0'..'9' } }) {
            // only the plain dotted form counts: "167772161", "10.1" or "0x0a.0.0.1" are not what the panel writes
            if (p.size != 4 || p.any { it.length > 3 }) return false
            val o = p.map { it.toInt() }
            if (o.any { it > 255 }) return false
            return o[0] == 10 || o[0] == 127 || (o[0] == 172 && o[1] in 16..31) || (o[0] == 192 && o[1] == 168) ||
                (o[0] == 169 && o[1] == 254) || (o[0] == 100 && o[1] in 64..127)
        }
        if (!h.all { it in 'a'..'z' || it in '0'..'9' || it == '-' || it == '.' }) return false
        if (p.last().all { it in '0'..'9' } || p.last().startsWith("0x")) return false // numeric forms that are not dotted quads
        return !h.contains('.') || h.endsWith(".local") || h.endsWith(".lan") || h.endsWith(".home.arpa")
    }

    /** Beacon text: "PORUMBEL1 <id> <port>". Returns (id, port) or null. */
    fun parseBeacon(text: String): Pair<String, Int>? {
        val p = text.trim().split(' ')
        if (p.size != 3 || p[0] != "PORUMBEL1") return null
        val port = p[2].toIntOrNull() ?: return null
        if (port !in 1..65535 || p[1].isEmpty()) return null
        return Pair(p[1], port)
    }

    /** Only camera pictures are uploaded. */
    fun isPhoto(name: String): Boolean {
        val n = name.lowercase()
        return !n.startsWith(".") && (n.endsWith(".jpg") || n.endsWith(".jpeg") || n.endsWith(".png") || n.endsWith(".dng") || n.endsWith(".webp"))
    }

    /** What a genuine PORUMBEL server answers to /api/proof?n=<nonce>. */
    fun proof(token: String, id: String, nonce: String): String {
        val mac = javax.crypto.Mac.getInstance("HmacSHA256")
        mac.init(javax.crypto.spec.SecretKeySpec(token.toByteArray(Charsets.UTF_8), "HmacSHA256"))
        return mac.doFinal("porumbel-proof|$id|${nonce.lowercase()}".toByteArray(Charsets.UTF_8))
            .joinToString("") { "%02x".format(it) }
    }

    fun sameText(a: String, b: String): Boolean =
        java.security.MessageDigest.isEqual(a.toByteArray(), b.toByteArray())

    fun encodeName(name: String): String =
        java.net.URLEncoder.encode(name, "UTF-8").replace("+", "%20")
}
