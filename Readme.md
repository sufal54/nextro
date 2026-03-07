Frame
+---------+---------+---------+---------------+
| version | flags | cmd | payload_len |
| u8 | u8 | u8 | u32 LE |
+---------+---------+---------+---------------+
| payload (payload_len bytes) |
+-----------------------------------------------+
| ttl (u32 LE) if flags & HAS_TTL != 0 |
+-----------------------------------------------+

Payload
+------------+------------------+------------+----------------+----------------+
| db_len | db_name | key_len | key | value |
| u16 LE | db_len bytes | u16 LE | key_len bytes | rest bytes |
+------------+------------------+------------+----------------+----------------+

flags
+-----------------+
0x00 -> None
0x01 -> No ttl and no compress
0x02 -> No ttl and compress with zstd
0x03 -> ttl and no compress
0x04 -> ttl and compress with zstd
0xff -> Error
+-----------------+

cmd
+-----------------+
0x01 -> Ping
0x02 -> Set
0x03 -> Get
0x04 -> Delete
+-----------------+
