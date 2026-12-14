A name says what the thing does, never a catch-all (`Manager`, `Service`, `Utils`) or an
abbreviation a newcomer wouldn't know; a single-letter lifetime or generic parameter only where one
letter is unambiguous. A value computed for one use is named for the result that use expects:
`set_readonly(is_archived)`, not `set_readonly(!is_editable)`. A name doesn't repeat what its type,
module or receiver already says: `user.messages()`, not `user.user_messages()`. Accessors follow std: `foo()`, `foo_mut()`, `set_foo()`, `take_foo()`,
`replace_foo()`, never `get_foo()`.

Question: does any name in this code break this rule?
