
(block_definition (identifier) @definition.type)
(list_definition (identifier) @definition.field)
(field_definition (identifier) @definition.field)
(macro_def (identifier) @definition.function)
(arg_def (identifier) @definition.parameter)


(source_file) @scope
(block_definition) @scope
(passport_block) @scope
(macros_block) @scope
(macro_def) @scope


(path (identifier) @reference)
(macro_invocation (identifier) @reference)
