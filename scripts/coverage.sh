cd /root/my_project_name
cargo llvm-cov clean --workspace
cargo llvm-cov --workspace --lib --all-features --fail-under-lines 80 --html
echo "Coverage report at /root/my_project_name/target/llvm-cov/html/index.html"
