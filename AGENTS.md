This projet is for an embedded ARM device. It must be compiled for `armv7-unknown-linux-gnueabihf`. 

It uses an old version of glibc. That's why we have:
 [target.armv7-unknown-linux-gnueabihf] rustflags = [“-C”, “target-feature=+crt-static”] 