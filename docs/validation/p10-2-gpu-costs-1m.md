| Operation | Median |
|---|---:|
| launch of an existing pipeline | 1893.8 µs |
| dispatch that makes its pipeline | 1983.0 µs |
| upload of 8 bytes | 1639.7 µs |
| upload of 1024 bytes | 1950.7 µs |
| upload of 16384 bytes | 1539.8 µs |
| upload of 65536 bytes | 1546.8 µs |
| upload of 262144 bytes | 1911.7 µs |
| upload of 1048576 bytes | 1706.9 µs |
| upload of 4194304 bytes | 4896.1 µs |
| upload of 16777216 bytes | 11918.8 µs |
| upload of 67108864 bytes | 57264.0 µs |
| download of 8 bytes | 2475.5 µs |
| download of 1024 bytes | 1865.2 µs |
| download of 16384 bytes | 2115.9 µs |
| download of 65536 bytes | 2436.7 µs |
| download of 262144 bytes | 2304.6 µs |
| download of 1048576 bytes | 2144.8 µs |
| download of 4194304 bytes | 2301.1 µs |
| download of 16777216 bytes | 11419.7 µs |
| download of 67108864 bytes | 77631.3 µs |

| device_sort of 1000000 keys | Count | Estimated ms |
|---|---:|---:|
| submissions | 4 | 7.6 |
| pipelines | 11 | 1.0 |
| uploaded_bytes | 50273104 | 43.0 |
| downloaded_bytes | 16252092 | 19.3 |
| estimate | | 70.8 |
| measured median | | 251.5 |

| Last repetition | ms |
|---|---:|
| recording and submitting the passes | 11.3 |
| waiting for the device and the mapping | 152.6 |
| host work between passes | 70.1 |
| total | 233.9 |
