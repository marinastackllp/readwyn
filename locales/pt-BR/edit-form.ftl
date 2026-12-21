## The rules of the form Edit details: crates/ryn-api/src/edit_form.rs, and the boards
## EditDetails*.dc.html of design/quire/.

# The label of the identifier of the Open Library work, which a fetch stores.
edit-form-open-library-work = Obra do Open Library
# The label of the identifier of the web address of a book (the scheme "uri").
edit-form-web-address = Endereço web
# An item of the author field that adds a new author: "Add “Kal” as a new author".
edit-form-new-author = Adicionar “{ $name }” como novo autor
# The second line of a library author in the author field.
edit-form-author-books = { $books ->
    [one] { $books } livro nesta biblioteca
    [many] { $books } de livros nesta biblioteca
   *[other] { $books } livros nesta biblioteca
}
