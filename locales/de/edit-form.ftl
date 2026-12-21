## The rules of the form Edit details: crates/ryn-api/src/edit_form.rs, and the boards
## EditDetails*.dc.html of design/quire/.

# The label of the identifier of the Open Library work, which a fetch stores.
edit-form-open-library-work = Werk bei Open Library
# The label of the identifier of the web address of a book (the scheme "uri").
edit-form-web-address = Webadresse
# An item of the author field that adds a new author: "Add “Kal” as a new author".
edit-form-new-author = „{ $name }“ als neuen Autor hinzufügen
# The second line of a library author in the author field.
edit-form-author-books = { $books ->
    [one] 1 Buch in dieser Bibliothek
   *[other] { $books } Bücher in dieser Bibliothek
}
