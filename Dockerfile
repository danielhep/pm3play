ARG CROSS_BASE_IMAGE
FROM $CROSS_BASE_IMAGE

# Install dependencies for adding repositories
RUN apt-get update && apt-get install -y \
    wget \
    software-properties-common \
    apt-transport-https \
    ca-certificates

# Add LLVM repository for Clang 10
RUN wget -O - https://apt.llvm.org/llvm-snapshot.gpg.key | apt-key add - && \
    add-apt-repository "deb http://apt.llvm.org/xenial/ llvm-toolchain-xenial-10 main"

# Install Clang 10 and libclang
RUN apt-get update && apt-get install -y \
    clang-10 \
    libclang-10-dev \
    llvm-10-dev

# Set environment variables for bindgen to find the new clang
ENV LIBCLANG_PATH=/usr/lib/llvm-10/lib
ENV LLVM_CONFIG_PATH=/usr/lib/llvm-10/bin/llvm-config
