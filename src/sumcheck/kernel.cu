extern "C" __global__ void sumcheck_reduce(const unsigned long long* evals,
                                           int half,
                                           unsigned long long* output) {
    extern __shared__ unsigned long long sdata[];
    unsigned int tid = threadIdx.x;
    unsigned int i = blockIdx.x * blockDim.x + threadIdx.x;

    // Load elements into shared memory
    unsigned long long val0 = (i < half) ? evals[2 * i] : 0;
    unsigned long long val1 = (i < half) ? evals[2 * i + 1] : 0;
    sdata[tid] = val0;
    sdata[tid + blockDim.x] = val1;
    __syncthreads();

    // Reduction for sum0 and sum1 (in shared memory)
    for (unsigned int s = blockDim.x / 2; s > 0; s >>= 1) {
        if (tid < s) {
            sdata[tid] += sdata[tid + s];
            sdata[tid + blockDim.x] += sdata[tid + blockDim.x + s];
        }
        __syncthreads();
    }

    // Write block result to global memory
    if (tid == 0) {
        atomicAdd(&output[0], sdata[0]);
        atomicAdd(&output[1], sdata[blockDim.x]);
    }
}
