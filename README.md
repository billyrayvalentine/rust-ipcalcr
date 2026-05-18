# ipcalcr
ipv4address info à la jodies.de/ipcalc

```
ipcalcr 10.20.1.67/19
Address:         10.20.1.67
Netmask:         255.255.224.0
=>
Network:        10.20.0.0
HostMin:        10.20.0.1
HostMax:        10.20.31.254
Broadcast:      10.20.31.255
Hosts/Net:      8190

```

## Test if an address is in a subnet
```
ipcalcr 5.60.126.126 in 5.60.96.0/19
true
```

```
ipcalcr 10.1.2.104 in 10.1.2.96/29
false
```

## Test if an address is in a file of CIDRs
```
cat tests/files/short.txt
3.4.12.4/32
3.5.140.0/22
15.190.244.0/22
15.230.15.29/32
15.230.15.76/31
15.230.221.0/24
15.248.168.0/21
23.254.120.0/21
35.180.0.0/16
51.85.0.0/16


ipcalcr 51.85.227.76 in -f tests/files/short.txt
51.85.227.76 is in 51.85.0.0/16
```

Written in Rust.  No dependencies.

.deb and RPM packages on the releases page
