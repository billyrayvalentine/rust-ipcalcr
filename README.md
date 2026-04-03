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

Written in Rust

.deb and RPM packages on the releases page
