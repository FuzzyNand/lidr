
"LIDR" @keyword.function
"ELIDR" @keyword.function
"passport" @keyword
"exports" @keyword
"export" @keyword
"#macros" @keyword.directive


(null_literal) @constant.builtin
(boolean_literal) @boolean
(number_literal) @number
(version_literal) @tag
(hash_literal) @string.special.symbol


(string_literal) @string
(bytes_string) @string.special
(path_string) @string.special.path
(secret_string) @string.special.key 


(env_var) @constant.macro 




(block_definition
  (identifier) @type.definition)


(passport_block
  "passport" @keyword
  "^" @punctuation.special)


(export_block
  (_) @keyword
  "^" @punctuation.special)


(list_definition
  (identifier) @property
  "*" @punctuation.special)


(nested_list_block
  (identifier) @label
  "^" @punctuation.special)




(field_definition
  (identifier) @variable.member
  "<" @operator)


(field_definition
  (identifier) @constant
  "=" @operator)


(type_identifier) @type
":" @punctuation.delimiter




(macro_def
  (identifier) @function.method
  "(" @punctuation.bracket
  ")" @punctuation.bracket)


(arg_def
  (identifier) @variable.parameter)


(macro_invocation
  "!" @function.macro
  (identifier) @function.call)


(path
  (identifier) @variable.builtin) 


"::" @punctuation.delimiter


[
  ";"
  ","
] @punctuation.delimiter

[
  "("
  ")"
] @punctuation.bracket

[
  "-"
  "\\" 
] @punctuation.special

[
  "+"
  "&"
  "|"
  ">>"
  "<<"
] @operator


"^" @punctuation.special


(comment) @comment @spell
