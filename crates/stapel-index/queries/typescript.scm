(program [
  (function_declaration name: (identifier) @name) @function
  (generator_function_declaration name: (identifier) @name) @function
  (function_signature name: (identifier) @name) @function
  (class_declaration name: (type_identifier) @name) @class
  (abstract_class_declaration name: (type_identifier) @name) @class
  (interface_declaration name: (type_identifier) @name) @interface
  (type_alias_declaration name: (type_identifier) @name) @type
  (enum_declaration name: (identifier) @name) @enum
])
(program (export_statement declaration: [
  (function_declaration name: (identifier) @name) @function
  (generator_function_declaration name: (identifier) @name) @function
  (function_signature name: (identifier) @name) @function
  (class_declaration name: (type_identifier) @name) @class
  (abstract_class_declaration name: (type_identifier) @name) @class
  (interface_declaration name: (type_identifier) @name) @interface
  (type_alias_declaration name: (type_identifier) @name) @type
  (enum_declaration name: (identifier) @name) @enum
  (internal_module name: [(identifier) (nested_identifier)] @name) @namespace
  (module name: [(identifier) (nested_identifier)] @name) @namespace
]))
(program (ambient_declaration [
  (function_signature name: (identifier) @name) @function
  (class_declaration name: (type_identifier) @name) @class
  (abstract_class_declaration name: (type_identifier) @name) @class
  (interface_declaration name: (type_identifier) @name) @interface
  (type_alias_declaration name: (type_identifier) @name) @type
  (enum_declaration name: (identifier) @name) @enum
  (internal_module name: [(identifier) (nested_identifier)] @name) @namespace
  (module name: [(identifier) (nested_identifier)] @name) @namespace
]))
(program (export_statement declaration: (ambient_declaration [
  (function_signature name: (identifier) @name) @function
  (class_declaration name: (type_identifier) @name) @class
  (abstract_class_declaration name: (type_identifier) @name) @class
  (interface_declaration name: (type_identifier) @name) @interface
  (type_alias_declaration name: (type_identifier) @name) @type
  (enum_declaration name: (identifier) @name) @enum
  (internal_module name: [(identifier) (nested_identifier)] @name) @namespace
  (module name: [(identifier) (nested_identifier)] @name) @namespace
])))
(program (expression_statement [
  (internal_module name: [(identifier) (nested_identifier)] @name) @namespace
  (module name: [(identifier) (nested_identifier)] @name) @namespace
]))
(program (module name: [(identifier) (nested_identifier)] @name) @namespace)
(class name: (type_identifier) @name) @class
(program [
  (class_declaration body: (class_body [
    (method_definition name: (property_identifier) @name) @method
    (method_signature name: (property_identifier) @name) @method
    (abstract_method_signature name: (property_identifier) @name) @method
  ]))
  (abstract_class_declaration body: (class_body [
    (method_definition name: (property_identifier) @name) @method
    (method_signature name: (property_identifier) @name) @method
    (abstract_method_signature name: (property_identifier) @name) @method
  ]))
  (interface_declaration body: (interface_body (method_signature name: (property_identifier) @name) @method))
])
(program (export_statement declaration: [
  (class_declaration body: (class_body [
    (method_definition name: (property_identifier) @name) @method
    (method_signature name: (property_identifier) @name) @method
    (abstract_method_signature name: (property_identifier) @name) @method
  ]))
  (abstract_class_declaration body: (class_body [
    (method_definition name: (property_identifier) @name) @method
    (method_signature name: (property_identifier) @name) @method
    (abstract_method_signature name: (property_identifier) @name) @method
  ]))
  (interface_declaration body: (interface_body (method_signature name: (property_identifier) @name) @method))
]))
(program (ambient_declaration [
  (class_declaration body: (class_body [
    (method_definition name: (property_identifier) @name) @method
    (method_signature name: (property_identifier) @name) @method
    (abstract_method_signature name: (property_identifier) @name) @method
  ]))
  (abstract_class_declaration body: (class_body [
    (method_definition name: (property_identifier) @name) @method
    (method_signature name: (property_identifier) @name) @method
    (abstract_method_signature name: (property_identifier) @name) @method
  ]))
  (interface_declaration body: (interface_body (method_signature name: (property_identifier) @name) @method))
]))
(program (export_statement declaration: (ambient_declaration [
  (class_declaration body: (class_body [
    (method_definition name: (property_identifier) @name) @method
    (method_signature name: (property_identifier) @name) @method
    (abstract_method_signature name: (property_identifier) @name) @method
  ]))
  (abstract_class_declaration body: (class_body [
    (method_definition name: (property_identifier) @name) @method
    (method_signature name: (property_identifier) @name) @method
    (abstract_method_signature name: (property_identifier) @name) @method
  ]))
  (interface_declaration body: (interface_body (method_signature name: (property_identifier) @name) @method))
])))
(program (ambient_declaration [
  (lexical_declaration (variable_declarator name: (identifier) @name) @variable)
  (variable_declaration (variable_declarator name: (identifier) @name) @variable)
]))
(program (export_statement declaration: (ambient_declaration [
  (lexical_declaration (variable_declarator name: (identifier) @name) @variable)
  (variable_declaration (variable_declarator name: (identifier) @name) @variable)
])))
(program (lexical_declaration (variable_declarator name: (identifier) @name) @variable))
(program (variable_declaration (variable_declarator name: (identifier) @name) @variable))
(program (export_statement declaration: (lexical_declaration (variable_declarator name: (identifier) @name) @variable)))
(program (export_statement declaration: (variable_declaration (variable_declarator name: (identifier) @name) @variable)))
(identifier) @ref
(type_identifier) @ref
(property_identifier) @ref
(shorthand_property_identifier) @ref
(shorthand_property_identifier_pattern) @ref
(import_statement source: (string . (string_fragment) @import .))
(export_statement source: (string . (string_fragment) @import .))
(import_require_clause source: (string . (string_fragment) @import .))
(call_expression function: (identifier) @_callee arguments: (arguments . (string . (string_fragment) @import .)) (#eq? @_callee "require"))
(call_expression function: (import) arguments: (arguments . (string . (string_fragment) @import .)))
