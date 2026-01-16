module.exports = grammar({
  name: 'lidr',

  
  extras: $ => [
    /\s/,
    $.comment,
  ],

  rules: {
    
    source_file: $ => seq(
      'LIDR',
      optional($.header_meta),
      ';',
      repeat($._statement),
      'ELIDR',
      optional(';') 
    ),

    header_meta: $ => seq(
      $.hash_literal,
      $.version_literal
    ),

    
    _statement: $ => choice(
      $.passport_block,
      $.macros_block,
      $.export_block,
      $.block_definition,
      $.list_definition,
      $.field_definition,
      $.relation_statement,
      $.macro_call_statement
    ),

    
    passport_block: $ => seq(
      'passport',
      '^',
      $._block_body,
      ';'
    ),

    macros_block: $ => seq(
      '#macros',
      repeat($.macro_def),
      ';'
    ),

    export_block: $ => seq(
      choice('export', 'exports'),
      '^',
      $._block_body,
      ';'
    ),

    block_definition: $ => seq(
      $.identifier,
      '^',
      $._block_body,
      ';'
    ),

    _block_body: $ => repeat1($._statement),

    
    list_definition: $ => seq(
      $.identifier,
      '*',
      optional(seq(':', $.type_identifier)),
      repeat1($.list_item),
      ';'
    ),

    list_item: $ => seq(
      choice(
        '-', 
        alias('\\', $.backslash) 
      ),
      choice(
        $._value,
        $.nested_list_block
      )
    ),

    nested_list_block: $ => seq(
      $.identifier,
      '^',
      $._block_body,
      ';'
    ),

    
    field_definition: $ => seq(
      $.identifier,
      optional(seq(':', $.type_identifier)),
      choice(
        seq('<', $._value), 
        seq('=', $._value)  
      ),
      ';'
    ),

    
    relation_statement: $ => seq(
      $.path,
      choice('>>', '<<', '>'),
      $.path,
      ';'
    ),

    
    macro_def: $ => seq(
      '@', 
      $.identifier,
      '(',
      optional(seq(
        $.arg_def,
        repeat(seq(',', $.arg_def))
      )),
      ')',
      optional(seq(choice(':', '->'), $.type_identifier)),
      $._block_body,
      ';'
    ),

    arg_def: $ => seq(
      $.identifier,
      optional(seq(':', $.type_identifier))
    ),

    macro_call_statement: $ => seq(
      $.macro_invocation,
      ';'
    ),

    macro_invocation: $ => seq(
      choice('!', '%'), 
      $.identifier,
      optional(seq(
        '(',
        optional(seq(
          $._value,
          repeat(seq(',', $._value))
        )),
        ')'
      ))
    ),

    
    _value: $ => choice(
      $.composition,
      $.term
    ),

    composition: $ => prec.left(1, seq(
      $.term,
      repeat1(seq(
        choice('+', '&', '|', '-', '*', '/'),
        $.term
      ))
    )),

    term: $ => choice(
      $.literal,
      $.path,
      $.env_var,
      $.macro_invocation,
      seq('(', $.composition, ')')
    ),

    path: $ => seq(
      $.identifier,
      repeat(seq('::', $.identifier))
    ),

    
    literal: $ => choice(
      $.hash_literal,
      $.secret_string,
      $.path_string,
      $.bytes_string,
      $.string_literal,
      $.number_literal,
      $.version_literal,
      $.boolean_literal,
      $.null_literal
    ),

    hash_literal: $ => /~[a-fA-F0-9]+/,
    
    
    secret_string: $ => seq(choice('s', 'S'), $.string_literal),
    path_string: $ => seq(choice('p', 'P'), $.string_literal),
    bytes_string: $ => seq(choice('b', 'B'), $.string_literal),

    string_literal: $ => choice(
      seq('"', repeat(choice(/[^"\\\n]/, /\\./)), '"'),
      seq("'", repeat(choice(/[^'\\\n]/, /\\./)), "'")
    ),

    number_literal: $ => token(seq(
      choice(
        /0x[0-9a-fA-F_]+/,
        /0b[01_]+/,
        /-?\d+(_\d+)*(\.\d+(_\d+)*)?([eE][+-]?\d+)?/
      ),
      optional(choice(
        'u8', 'u16', 'u32', 'u64', 'u128', 'usize',
        'i8', 'i16', 'i32', 'i64', 'i128', 'isize',
        'f32', 'f64', 'f16', 'f128',
        'ptr', 'id'
      ))
    )),

    version_literal: $ => /v\d+(\.\d+){0,2}(\.[a-zA-Z0-9]+)?/,
    
    boolean_literal: $ => choice('true', 'false'),
    null_literal: $ => 'null',
    
    env_var: $ => seq('$', $.identifier),

    // === IDENTIFIERS ===
    identifier: $ => /[a-zA-Z_][a-zA-Z0-9_]*/,
    
    // Типы могут содержать дженерики Vec<u8> (упрощенно)
    type_identifier: $ => /[a-zA-Z][a-zA-Z0-9_\[\]<>,]*/,

    comment: $ => token(choice(
      seq('
      seq('#', /.*/), 
      seq('/*', /[^*]*\*+([^, '/')
    )),
  }
});
