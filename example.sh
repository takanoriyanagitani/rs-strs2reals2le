#!/bin/zsh

wsm="./strs2reals2le.wasm"
bin="./strs2reals2le"

iheavy='./sample.d/in.nums.txt.zst'

run_wasi() {
	cat /dev/stdin |
		wasmtime \
      run \
			"${wsm}"
}

run_native() {
	cat /dev/stdin |
    "${bin}"
}

geninput(){
  echo generating input file...

  mkdir -p ./sample.d

  seq 1 167772160 |
    zstd -1 |
    dd of="${iheavy}" bs=1048576 status=progress
}

echo simple inputs
echo 3.776 | run_wasi | od -t f4 -An -v
printf 3.776 | run_wasi | od -t f4 -An -v
printf 3.776 | run_wasi | xxd
echo

echo benchmark
test -f "${iheavy}" || geninput

time cat "${iheavy}" |
  zstdcat |
  run_wasi |
  dd of=/dev/null bs=1048576 status=progress
