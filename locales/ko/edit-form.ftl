## The rules of the form Edit details: crates/ryn-api/src/edit_form.rs, and the boards
## EditDetails*.dc.html of design/quire/.

# The label of the identifier of the Open Library work, which a fetch stores.
edit-form-open-library-work = Open Library 작품
# The label of the identifier of the web address of a book (the scheme "uri").
edit-form-web-address = 웹 주소
# An item of the author field that adds a new author: "Add “Kal” as a new author".
edit-form-new-author = “{ $name }”을(를) 새 저자로 추가
# The second line of a library author in the author field.
edit-form-author-books = { $books ->
   *[other] 이 서재의 책 { $books }권
}
