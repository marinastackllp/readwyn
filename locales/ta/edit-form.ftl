## The rules of the form Edit details: crates/ryn-api/src/edit_form.rs, and the boards
## EditDetails*.dc.html of design/quire/.

# The label of the identifier of the Open Library work, which a fetch stores.
edit-form-open-library-work = Open Library படைப்பு
# The label of the identifier of the web address of a book (the scheme "uri").
edit-form-web-address = இணைய முகவரி
# An item of the author field that adds a new author: "Add “Kal” as a new author".
edit-form-new-author = “{ $name }”-ஐப் புதிய ஆசிரியராகச் சேர்
# The second line of a library author in the author field.
edit-form-author-books = { $books ->
    [one] இந்த நூலகத்தில் 1 புத்தகம்
   *[other] இந்த நூலகத்தில் { $books } புத்தகங்கள்
}
