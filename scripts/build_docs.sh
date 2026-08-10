cd /root/my_project_name
rm -rf docs/book
mdbook build ./docs
echo "Book built at /root/my_project_name/docs/book/index.html"
echo "Serve it with: python3 -m http.server 8080 -d /root/my_project_name/docs/book"
