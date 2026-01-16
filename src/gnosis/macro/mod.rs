
#[macro_export]
macro_rules! pest_enum_switch {
    ($pair:expr, { $($rule:path => $code:expr),* $(,)? }) => {
        {
            
            let inner = $pair.into_inner().next()
                .ok_or_else(|| crate::gnosis::pest::types::AstError::MissingRule("Empty enum pair".into()))?;
            
            
            match inner.as_rule() {
                $(
                    $rule => { $code }
                )*
                _ => return Err(crate::gnosis::pest::types::AstError::WrongRule {
                    expected: "one of variants".into(),
                    actual: format!("{:?}", inner.as_rule())
                })
            }
        }
    };
}



#[macro_export]
macro_rules! pest_required {
    ($pair:expr, $rule:path) => {
        $pair.clone().into_inner()
            .find(|p| p.as_rule() == $rule)
            .ok_or_else(|| crate::gnosis::pest::types::AstError::MissingRule(format!("{:?}", $rule)))?
            .as_str().to_string() 
    };
}



#[macro_export]
macro_rules! pest_exists {
    ($pair:expr, $rule:path) => {
        $pair.clone().into_inner().any(|p| p.as_rule() == $rule)
    };
}

#[macro_export]
macro_rules! impl_from_pest {
    
    ($target:ty, $rule:path, $inner_func:expr) => {
        impl crate::point::parser::FromPest for $target {
            fn from_pest(pair: crate::gnosis::pest::Pair<crate::point::parser::Rule>) -> crate::gnosis::prelude::Result<Self> {
                crate::gnosis::pest::service::ensure_rule(&pair, $rule)?;
                $inner_func(pair)
            }
        }
    };
}

#[macro_export]
macro_rules! define_id {
    ($name:ident) => {
        #[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[repr(transparent)] 
        pub struct $name(pub u32);

        impl $name {
            pub const NONE: Self = Self(u32::MAX);

            #[inline(always)]
            pub fn idx(&self) -> usize { self.0 as usize }

            #[inline(always)]
            pub fn is_none(&self) -> bool { self.0 == u32::MAX }
        }
        
        
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                if self.is_none() {
                    write!(f, "NONE")
                } else {
                    write!(f, "#{}({})", stringify!($name), self.0)
                }
            }
        }
    };
}

#[macro_export]
macro_rules! define_hash_fn {
    
    ($name:ident, $prefix:expr, |$h:ident, $arena:ident, $idx:ident| $body:block) => {
        fn $name<'bump, 'a, S: DataStorage<'a>>($arena: &LidrArena<'bump, 'a, S>, $idx: usize, $h: &mut DefaultHasher) {
            $h.update($prefix);
            $body
        }
    };
    
    (raw $name:ident, |$h:ident, $arena:ident, $idx:ident| $body:block) => {
        fn $name<'bump, 'a, S: DataStorage<'a>>($arena: &LidrArena<'bump, 'a, S>, $idx: usize, $h: &mut DefaultHasher) {
            $body
        }
    };
}

#[macro_export]
macro_rules! define_index {
    ($name:ident, $raw:ty) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[repr(transparent)] 
        pub struct $name(pub $raw);

        impl $name {
            pub const NONE: Self = Self(<$raw>::MAX);
            
            #[inline(always)]
            pub fn new(val: usize) -> Self { Self(val as $raw) }
            
            #[inline(always)]
            pub fn raw(&self) -> $raw { self.0 }
            
            #[inline(always)]
            pub fn idx(&self) -> usize { self.0 as usize }
            
            #[inline(always)]
            pub fn is_valid(&self) -> bool { self.0 != <$raw>::MAX }
            
            #[inline(always)]
            pub fn is_none(&self) -> bool { self.0 == <$raw>::MAX }
        }
        
        
        impl<T> std::ops::Index<$name> for Vec<T> {
            type Output = T;
            #[inline(always)]
            fn index(&self, index: $name) -> &Self::Output {
                &self[index.0 as usize]
            }
        }
        impl<T> std::ops::IndexMut<$name> for Vec<T> {
            #[inline(always)]
            fn index_mut(&mut self, index: $name) -> &mut Self::Output {
                &mut self[index.0 as usize]
            }
        }
    };
}

#[macro_export]
macro_rules! define_bump_struct {
    
    
    
    (
        $(#[$meta:meta])*
        pub struct $name:ident < $bump:lifetime, $life:lifetime, $S:ident : $Trait:path > {
            $($rest:tt)*
        }
    ) => {
        define_bump_struct!(
            @step_complex
            
            { $(#[$meta])* }                        
            { $name }                               
            { $bump, $life, $S, $Trait }            
            { bump, base_cap }                      
            
            { }                                     
            { }                                     
            { }                                     
            
            $($rest)*
        );
    };

    
    
    
    (
        $(#[$meta:meta])*
        pub struct $name:ident $( < $bump:lifetime > )? {
            $($rest:tt)*
        }
    ) => {
        define_bump_struct!(
            @step_simple
            
            { $(#[$meta])* }                        
            { $name }                               
            { $($bump)? }                           
            { bump, base_cap }                      
            
            { }                                     
            { }                                     
            { }                                     
            
            $($rest)*
        );
    };

    
    
    

    
    (
        @step_complex
        { $($meta:tt)* } { $name:ident } { $bump:lifetime, $life:lifetime, $S:ident, $Trait:path } { $bump_var:ident, $cap_var:ident }
        { $($fields:tt)* } { $($inits:tt)* } { $($clears:ident)* }
        
        $(#[$attr:meta])* 
        pub $field:ident : Vec < $inner:ty > = $shift:expr 
        $(, $($rest:tt)*)?
    ) => {
        define_bump_struct!(
            @step_complex
            { $($meta)* } { $name } { $bump, $life, $S, $Trait } { $bump_var, $cap_var }
            {
                $($fields)*
                $(#[$attr])*
                pub $field: crate::gnosis::bump::BumpVec<$bump, $inner>,
            }
            {
                $($inits)*
                
                $field: crate::gnosis::bump::BumpVec::with_capacity_in($cap_var >> $shift, $bump_var),
            }
            {
                $($clears)* $field
            }
            $($($rest)*)?
        );
    };

    
    (
        @step_complex
        { $($meta:tt)* } { $name:ident } { $bump:lifetime, $life:lifetime, $S:ident, $Trait:path } { $bump_var:ident, $cap_var:ident }
        { $($fields:tt)* } { $($inits:tt)* } { $($clears:ident)* }
        
        $(#[$attr:meta])* 
        pub $field:ident : HashMap < $k:ty, $v:ty > = $shift:expr 
        $(, $($rest:tt)*)?
    ) => {
        define_bump_struct!(
            @step_complex
            { $($meta)* } { $name } { $bump, $life, $S, $Trait } { $bump_var, $cap_var }
            {
                $($fields)*
                $(#[$attr])*
                
                pub $field: crate::gnosis::hash::HashMap<$k, $v>,
            }
            {
                $($inits)*
                
                
                $field: crate::gnosis::hash::new_map($cap_var >> $shift),
            }
            {
                $($clears)* $field
            }
            $($($rest)*)?
        );
    };

    
    (
        @step_complex
        { $($meta:tt)* } { $name:ident } { $bump:lifetime, $life:lifetime, $S:ident, $Trait:path } { $bump_var:ident, $cap_var:ident }
        { $($fields:tt)* } { $($inits:tt)* } { $($clears:ident)* }
    ) => {
        $($meta)*
        pub struct $name<$bump, $life, $S: $Trait> {
            #[serde(skip)]
            pub $bump_var: &'bump crate::gnosis::bump::Bump,
            
            pub storage: $S,
            
            #[serde(skip)]
            pub _marker: std::marker::PhantomData<&$life ()>,

            $($fields)*
        }

        impl<$bump, $life, $S: $Trait> $name<$bump, $life, $S> {
            #[inline(always)]
            pub fn new($bump_var: &'bump crate::gnosis::bump::Bump, storage: $S, capacity_bytes: usize) -> Self {
                
                let $cap_var = capacity_bytes >> 4;
                Self {
                    $bump_var,
                    storage,
                    _marker: std::marker::PhantomData,
                    $($inits)*
                }
            }

            #[inline(always)]
            pub fn clear(&mut self) {
                $( self.$clears.clear(); )*
                self.storage.clear();
            }
        }
    };

    
    
    

    
    (
        @step_simple
        { $($meta:tt)* } { $name:ident } { $($bump:lifetime)? } { $bump_var:ident, $cap_var:ident }
        { $($fields:tt)* } { $($inits:tt)* } { $($clears:ident)* }
        
        $(#[$attr:meta])* 
        pub $field:ident : Vec < $inner:ty > = $shift:expr 
        $(, $($rest:tt)*)?
    ) => {
        define_bump_struct!(
            @step_simple
            { $($meta)* } { $name } { $($bump)? } { $bump_var, $cap_var }
            {
                $($fields)*
                $(#[$attr])*
                pub $field: crate::gnosis::bump::BumpVec<'bump, $inner>,
            }
            {
                $($inits)*
                $field: crate::gnosis::bump::BumpVec::with_capacity_in($cap_var >> $shift, $bump_var),
            }
            {
                $($clears)* $field
            }
            $($($rest)*)?
        );
    };

    
    (
        @step_simple
        { $($meta:tt)* } { $name:ident } { $($bump:lifetime)? } { $bump_var:ident, $cap_var:ident }
        { $($fields:tt)* } { $($inits:tt)* } { $($clears:ident)* }
        
        $(#[$attr:meta])* 
        pub $field:ident : HashMap < $k:ty, $v:ty > = $shift:expr 
        $(, $($rest:tt)*)?
    ) => {
        define_bump_struct!(
            @step_simple
            { $($meta)* } { $name } { $($bump)? } { $bump_var, $cap_var }
            {
                $($fields)*
                $(#[$attr])*
                
                pub $field: crate::gnosis::hash::HashMap<$k, $v>,
            }
            {
                $($inits)*
                
                $field: crate::gnosis::hash::new_map($cap_var >> $shift),
            }
            {
                $($clears)* $field
            }
            $($($rest)*)?
        );
    };

    
    (
        @step_simple
        { $($meta:tt)* } { $name:ident } { $($bump:lifetime)? } { $bump_var:ident, $cap_var:ident }
        { $($fields:tt)* } { $($inits:tt)* } { $($clears:ident)* }
    ) => {
        $($meta)*
        pub struct $name<'bump> {
            #[serde(skip)]
            pub $bump_var: &'bump crate::gnosis::bump::Bump,
            $($fields)*
        }

        impl<'bump> $name<'bump> {
            #[inline(always)]
            pub fn new($bump_var: &'bump crate::gnosis::bump::Bump, capacity_bytes: usize) -> Self {
                let $cap_var = capacity_bytes >> 4;
                Self {
                    $bump_var,
                    $($inits)*
                }
            }

            #[inline(always)]
            pub fn clear(&mut self) {
                $( self.$clears.clear(); )*
            }
        }
    };
}


#[macro_export]
#[cfg(debug_assertions)]
macro_rules! trace {
    ($self:expr, $fmt:literal, $($arg:tt)*) => {
        if std::env::var("LIDR_DEBUG").is_ok() {
            let safe_char = $self.cursor.curr().map(|c| c as char).unwrap_or('?');
            println!("[PTR] '{}' | {}", safe_char, format!($fmt, $($arg)*));
        }
    };
    ($self:expr, $msg:literal) => { trace!($self, "{}", $msg) };
}

#[macro_export]
#[cfg(not(debug_assertions))]
macro_rules! trace { ($($tt:tt)*) => {}; }

#[macro_export]
macro_rules! iter_algo {
    ($len:expr, $range:expr, $body:expr) => {
        if $len < PARALLEL_THRESHOLD {
            $range.for_each($body);
        } else {
            $range.into_par_iter().for_each($body);
        }
    };
}

#[macro_export]
macro_rules! swar_mask {
    
    ($word:expr, $($needle:expr),+ $(,)?) => {
        {
            let w = $word;
            let mut result_mask = 0u64;
            
            
            $(
                
                
                
                let pattern = $crate::gnosis::swar::service::broadcast($needle);
                
                
                let xor = w ^ pattern;
                
                
                
                result_mask |= $crate::gnosis::swar::service::zero_byte_mask(xor);
            )+
            
            result_mask
        }
    };
}

#[macro_export]
macro_rules! mk_getter {
    
    (
        $(
            fn $fname:ident ( $tag_pat:pat ) -> $ret_ty:ty , $method:ident
        );* $(;)?
    ) => {
        $(
            #[inline(always)]
            pub fn $fname<'borrow, 'bump, 'a, S: $crate::point::gets::data::DataStorage<'a>>(
                arena: &'borrow LidrArena<'bump, 'a, S>, 
                id: ValId
            ) -> Option<&'borrow $ret_ty> {
                let idx = id.0 as usize;
                unsafe {
                    if idx >= arena.val_tags.len() { return None; }
                    
                    let tag = *arena.val_tags.get_unchecked(idx);
                    if !matches!(tag, $tag_pat) { return None; }
                    
                    let data = *arena.val_data.get_unchecked(idx);
                    let typed_id = std::mem::transmute::<u32, _>(data as u32);
                    
                    arena.storage.$method(typed_id)
                }
            }
        )*
    };

    
    
    (
        $(
            fn $fname:ident ( $tag_pat:pat ) -> $ret_ty:ty , $method:ident 
            map |$arg:ident| $body:block
        );* $(;)?
    ) => {
        $(
            #[inline(always)]
            pub fn $fname<'bump, 'a, S: $crate::point::gets::data::DataStorage<'a>>(
                arena: &LidrArena<'bump, 'a, S>, 
                id: ValId
            ) -> Option<$ret_ty> {
                let idx = id.0 as usize;
                unsafe {
                    if idx >= arena.val_tags.len() { return None; }
                    
                    let tag = *arena.val_tags.get_unchecked(idx);
                    if !matches!(tag, $tag_pat) { return None; }
                    
                    let data = *arena.val_data.get_unchecked(idx);
                    let typed_id = std::mem::transmute::<u32, _>(data as u32);
                    
                    match arena.storage.$method(typed_id) {
                        Some($arg) => { $body },
                        None => None
                    }
                }
            }
        )*
    };
}

#[macro_export]
macro_rules! mk_add {
    
    (
        stmt $name:ident ($($arg:ident : $ty:ty),*) => $kind:ident {
            $( $field:ident <- $val:tt ),+ ; 
            $( LEDGER($this_l:ident) -> $ledger_code:block )?
            SPAN -> $span_vec:ident;
            HASH -> $hash_vec:ident
        }
    ) => {
        #[inline(always)]

        pub fn $name<D: $crate::point::manager::MutationDriver<'a, S>>(
            &mut self, 
            $($arg : $ty),*, 
            span: $crate::point::gets::syntax::Range,
            driver: &mut D,
            hasher_stack: &mut Vec<crate::gnosis::hash::DefaultHasher>
        ) -> StmtId {
            use $crate::point::gets::constants::$kind;
            
            let idx = self.$span_vec.len() as u32;
            
            $( mk_add!(@push self, $field, $val); )+
            self.$span_vec.push(span);

            let stmt_id = $crate::point::gets::syntax::StmtId(idx);

            driver.on_stmt_added(self, hasher_stack, stmt_id);

            {
                let arena = &mut *self;
                $crate::point::check::types::CheckerLocal::check_hot(arena, $kind, idx as usize);
            }
            
            let digest = {
                let mut local_hasher = crate::gnosis::hash::DefaultHasher::default();
                let arena_ref = unsafe { &*(self as *const _) };
                $crate::point::hasher::dispatch_hash_update(arena_ref, $kind, idx as usize, &mut local_hasher);
                local_hasher.finalize_reset()
            };

            let h_id = self.put_hash(digest);
            self.$hash_vec.push(h_id);
            
            if let Some(parent_hasher) = hasher_stack.last_mut() {
                parent_hasher.update(digest.as_bytes());
            }

            self.register_stmt($kind, stmt_id)
        }
    };

    
    (
        val $name:ident ($tag_arg:ident : $tag_ty:ty, $data_arg:ident : u64) -> $ret:ident {
            $($field:ident <- $val:tt),+ ; 
            SPAN -> $span_vec:ident;
            HASH -> $hash_vec:ident
        }
    ) => {
        #[inline(always)]
        pub fn $name(&mut self, $tag_arg : $tag_ty, $data_arg : u64, span: $crate::point::gets::syntax::Range) -> $ret {
            let idx = self.$span_vec.len() as usize;
            $( mk_add!(@push self, $field, $val); )+
            self.$span_vec.push(span);
            
            
            self.$hash_vec.push($crate::point::gets::syntax::HashId(0));
            
            $ret(idx as u32)
        }
    };

    
    (
        raw $name:ident ( $($arg:ident : $ty:ty),* ) -> $ret_type:ident {
            $( $field:ident <- $val:tt ),+ ;
            SPAN -> $span_vec:ident
        }
    ) => {
        #[inline(always)]
        pub fn $name(&mut self, $($arg : $ty),*, span: $crate::point::gets::syntax::Range) -> $ret_type {
            let idx = self.$span_vec.len() as u32;
            $( mk_add!(@push self, $field, $val); )+
            self.$span_vec.push(span);
            $ret_type(idx)
        }
    };

    (@push $obj:ident, $field:ident, ($start:expr, $len:expr)) => {
        $obj.$field.push($crate::point::gets::syntax::Range { start: $start, len: $len });
    };
    (@push $obj:ident, $field:ident, $val:expr) => {
        $obj.$field.push($val);
    };
}

#[macro_export]
macro_rules! mk_range {
    ($name:ident, $data_field:ident, $range_field:ident, $slice_type:ty => $ret:ident) => {
        #[inline(always)]
        pub fn $name(&mut self, items: &[$slice_type]) -> $ret {
            let start = self.$data_field.len() as u32;
            let len = items.len() as u32;
            self.$data_field.extend_from_slice(items);
            let idx = self.$range_field.len() as u32;
            self.$range_field.push($crate::point::gets::syntax::Range { start, len });
            $ret(idx)
        }
    };

    (block $name:ident, $data_field:ident, $range_field:ident, $hash_field:ident) => {
        
        #[inline(always)]
        pub fn $name(
            &mut self, 
            stmts: &[StmtId], 
            hasher: &mut crate::gnosis::hash::DefaultHasher
        ) -> BlockId {
            let mut temp_hasher = hasher.clone();
            let arena_ref = unsafe { &*(self as *const _) };
            
            $crate::point::hasher::dispatch_hash_update(
                arena_ref, 
                $crate::point::gets::constants::TAG_BLOCK, 
                self.$range_field.len(), 
                &mut temp_hasher
            );
            let digest = temp_hasher.finalize_reset();
            self.put_block_with_hash(stmts, digest)
        }

        
        #[inline(always)]
        pub fn put_block_with_hash(
            &mut self,
            stmts: &[StmtId],
            digest: crate::gnosis::hash::HashDigest
        ) -> BlockId {
            let start = self.$data_field.len() as u32;
            let len = stmts.len() as u32;
            self.$data_field.extend_from_slice(stmts);
            let idx = self.$range_field.len() as u32;
            self.$range_field.push($crate::point::gets::syntax::Range { start, len });
            
            let h_id = self.put_hash(digest);
            self.$hash_field.push(h_id);
            
            BlockId(idx)
        }
    };
}

#[macro_export]
macro_rules! mk_pool {
    
    ($name:ident, $method:ident, $type:ty => $ret:ident) => {
        #[inline(always)]
        pub fn $name(&mut self, val: $type) -> $ret {
            self.storage.$method(val)
        }
    };
}

#[macro_export]
macro_rules! mk_get {
    
    ($name:ident($id_ty:ty) -> $ret_ty:ty, $field:ident) => {
        #[inline(always)]
        pub fn $name(&self, id: $id_ty) -> Option<$ret_ty> {
            self.$field.get(id.0 as usize).copied()
        }
    };
    
    (ref $name:ident($id_ty:ty) -> $ret_ty:ty, $field:ident) => {
        #[inline(always)]
        pub fn $name(&self, id: $id_ty) -> Option<&$ret_ty> {
            self.$field.get(id.0 as usize)
        }
    };
    
    
    ($name:ident($id_ty:ty) -> $ret_ty:ty, $field:ident => $method:ident) => {
        #[inline(always)]
        pub fn $name(&self, id: $id_ty) -> Option<$ret_ty> {
            let ref_id = *self.$field.get(id.0 as usize)?;
            self.storage.$method(ref_id)
        }
    };
    
    (resolve $name:ident($id_ty:ty) -> $ret_ty:ty, $method:ident) => {
        #[inline(always)]
        pub fn $name(&self, id: $id_ty) -> Option<$ret_ty> {
            self.storage.$method(id).copied()
        }
    };
}


#[macro_export]
macro_rules! report {
    ($arena:expr, $tag:ident, $loc:expr, $arg:expr, $span:expr) => {
        $arena.report_error($crate::point::gets::constants::$tag, $loc as u32, $arg as u64, $span)
    };
}


#[macro_export]
macro_rules! branchless_select {
    (
        
        $($cond:expr => $val:expr),+ ,
        
        else $def:expr
    ) => {{
        let mut result: u64 = 0;
        let mut taken: u64 = 0; 

        $(
            
            let current_mask = $crate::gnosis::branchless::service::mask_u64($cond);
            
            
            let effective_mask = current_mask & !taken;
            
            
            result |= ($val as u64) & effective_mask;
            
            
            taken |= effective_mask;
        )+

        
        result |= ($def as u64) & !taken;
        
        result
    }};
}

#[macro_export]
macro_rules! impl_selectable {
    ($($t:ty),*) => {
        $(
            impl Selectable for $t {
                #[inline(always)]
                fn select(cond: bool, a: Self, b: Self) -> Self {
                    
                    let mask = (cond as $t).wrapping_neg();
                    (a & mask) | (b & !mask)
                }
            }
        )*
    };
}


#[macro_export]
macro_rules! select {
    ($cond:expr, $a:expr, $b:expr) => {
        $crate::gnosis::branchless::service::Selectable::select($cond, $a, $b)
    };
}



#[macro_export]
macro_rules! check_diagnostics {
    ($target:ty, {
        $(
            $tag:ident => {
                severity: $sev:ident,
                code: $code:literal,
                title: $title:literal,
                msg: |$arena_var:ident, $resolve_var:ident, $arg_var:ident, $loc_var:ident| $body:block
            }
        ),* $(,)?
    }) => {
        impl $target {
            
            pub fn describe<'a, S: $crate::point::gets::data::DataStorage<'a>>(
                arena: &$crate::point::gets::syntax::LidrArena<'_, 'a, S>, 
                tag: u8, 
                arg_raw: u64, 
                loc: usize
            ) -> Option<$crate::point::check::types::DiagnosticInfo> {
                use $crate::point::check::types::{DiagnosticInfo, Severity}; 
                match tag {
                    $(
                        $crate::point::gets::constants::$tag => {
                            let $arena_var = arena;
                            let $loc_var = loc;
                            let $arg_var = arg_raw;

                            
                            let $resolve_var = |id: u32| -> &str {
                                use $crate::point::gets::syntax::StrId;
                                arena.get_bytes(StrId(id))
                                    .map(|bytes| unsafe { std::str::from_utf8_unchecked(bytes) })
                                    .unwrap_or("???")
                            };

                            let message = $body;

                            Some(DiagnosticInfo {
                                severity: Severity::$sev,
                                code: $code,
                                title: $title,
                                message,
                            })
                        }
                    )*
                    _ => None
                }
            }
        }
    };
}

#[macro_export]
macro_rules! check_pipeline {
    
    (loc, $target:ty, [ $($rule:expr),* $(,)? ]) => {
        impl $target {
            #[inline(always)]
            pub fn check_hot<'a, S: $crate::point::gets::data::DataStorage<'a>>(
                arena: &mut $crate::point::gets::syntax::LidrArena<'_, 'a, S>, 
                kind: u8, 
                idx: usize
            ) {
                $(
                    $rule.check_single(arena, kind, idx);
                )*
            }
        }
    };

    
    (glob, $target:ty, [ $($rule:expr),* $(,)? ]) => {
        impl $target {
            pub fn validate(ledger: &$crate::point::gets::syntax::GlobalLedger) -> Vec<$crate::point::gets::syntax::GlobalError> {
                let mut errors = Vec::new(); 
                
                $(
                    $rule.check(ledger, &mut errors);
                )*
                
                errors
            }
        }
    };

    (builder, $target:ty, [ $($rule:expr),* $(,)? ]) => {
        impl $target {
            pub fn run_checks<'a, 'bump, 'data, S: $crate::point::gets::data::DataStorage<'data>>(
                ctx: &mut $crate::point::gets::syntax::BuilderContext<'a, 'bump, 'data, S>
            ) {
                $(
                    $rule.check(ctx);
                )*
            }
        }
    };
}


#[macro_export]
macro_rules! mk_storage_get {
    
    
    ($method:ident, $id_ty:ty => $ret_ty:ty) => {
        #[inline(always)]
        pub fn $method(&self, id: $id_ty) -> Option<$ret_ty> {
            self.storage.$method(id)
        }
    };
}

#[macro_export]
macro_rules! impl_vec_access {
    ($put:ident, $get:ident, $vec:ident, $val_ty:ty, $id_ty:ident) => {
        #[inline(always)]
        fn $put(&mut self, v: $val_ty) -> $id_ty {
            let idx = self.$vec.len() as u32;
            self.$vec.push(v);
            $id_ty(idx)
        }

        #[inline(always)]
        fn $get(&self, id: $id_ty) -> Option<&$val_ty> {
            self.$vec.get(id.0 as usize)
        }
    };
}

#[macro_export]
macro_rules! impl_getter {
    
    ($name:ident, $vec:ident, $ret_ty:ty) => {
        fn $name<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
            let arena = get_arena!(env);
            if let Some(val) = arena.$vec.get(idx as usize) {
                val.0 as u32
            } else {
                u32::MAX 
            }
        }
    };
    
    (raw $name:ident, $vec:ident, $ret_ty:ty) => {
        fn $name<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
            let arena = get_arena!(env);
            if let Some(val) = arena.$vec.get(idx as usize) {
                *val as u32
            } else {
                0
            }
        }
    };
    
    (opt $name:ident, $vec:ident, $ret_ty:ty) => {
        fn $name<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
            let arena = get_arena!(env);
            if let Some(val) = arena.$vec.get(idx as usize) {
                
                val.0
            } else {
                u32::MAX
            }
        }
    };
}


#[macro_export]
macro_rules! impl_setter {
    
    ($name:ident, $vec:ident, $val_ty:path) => {
        fn $name<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32, val: u32) {
            let arena = get_arena!(env);
            if let Some(entry) = arena.$vec.get_mut(idx as usize) {
                *entry = $val_ty(val);
            }
        }
    };
    
    (raw $name:ident, $vec:ident, $cast_ty:ty) => {
        fn $name<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32, val: u32) {
            let arena = get_arena!(env);
            if let Some(entry) = arena.$vec.get_mut(idx as usize) {
                *entry = val as $cast_ty;
            }
        }
    };
}

#[macro_export]
macro_rules! impl_storage_io {
    (
        type: $rust_type:ty,
        id: $id_type:ident,
        pool_put: $put_method:ident,
        pool_get: $get_method:ident,
        
        
        from_bytes: |$bytes_arg:ident| $from_expr:expr,
        
        
        to_bytes: |$obj_arg:ident| $to_expr:expr,
        
        funcs: ($fn_create:ident, $fn_read:ident, $fn_len:ident)
    ) => {
        
        fn $fn_create<'a, S: DataStorage<'a>>(mut env: FunctionEnvMut<LidrHostEnv>, ptr: u32, len: u32) -> u32 {
            if !env.data_mut().check_mem_limit(len as u64) { return u32::MAX; }
            
            let memory = get_memory!(env).clone();
            let view = memory.view(&env);
            let wasm_ptr = WasmPtr::<u8>::new(ptr);
            let mut buffer = vec![0u8; len as usize];
            
            if wasm_ptr.slice(&view, len).and_then(|s| s.read_slice(&mut buffer)).is_ok() {
                
                let $bytes_arg = buffer;
                
                
                
                if let Some(obj) = $from_expr {
                    let arena = get_arena!(env);
                    return arena.$put_method(obj).0;
                }
            }
            u32::MAX
        }

        
        fn $fn_read<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, id: u32, ptr: u32) {
            let arena_ptr = env.data().arena_ptr as *const LidrArena<S>;
            let data_bytes = unsafe {
                
                if let Some($obj_arg) = (*arena_ptr).$get_method($crate::point::gets::syntax::$id_type(id)) {
                    
                    $to_expr
                } else {
                    return;
                }
            };
            
            let memory = get_memory!(env).clone();
            let view = memory.view(&env);
            let wasm_ptr = WasmPtr::<u8>::new(ptr);
            
            
            let _ = wasm_ptr.slice(&view, data_bytes.len() as u32).map(|slice| slice.write_slice(&data_bytes));
        }

        
        fn $fn_len<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, id: u32) -> u32 {
            let arena = get_arena!(env);
            if let Some($obj_arg) = arena.$get_method($crate::point::gets::syntax::$id_type(id)) {
                let bytes = $to_expr;
                bytes.len() as u32
            } else {
                0
            }
        }
    };
}

#[macro_export]
macro_rules! register_reserved_block {
    ($keyword:literal, $parser_fn:path) => {
        inventory::submit! {
            $crate::point::gets::reserved::ReservedBlockRegistration {
                keyword: $keyword,
                parser_fn: $parser_fn,
            }
        }
    };
}

#[macro_export]
macro_rules! define_reserved_block {
    (
        name: $block_name:ident,
        data: $data_name:ident,
        variant: $variant:ident,
        factory: $factory_name:ident,
        keyword: $keyword:literal,
        
        fields: {
            $( $key_const:ident => $field:ident : $mode:tt $( [ $req:tt ] )? ),* $(,)?
        },
        
        lists: {
            $( $list_key_const:ident => $list_field:ident : $list_mode:tt ),* $(,)?
        }
    ) => {
        impl $data_name {
            pub fn compute_hash(&self, ctx: &dyn ResolveContext, hasher: &mut DefaultHasher) {
                hasher.update($keyword.as_bytes());
                $( define_reserved_block!(@hash ctx, hasher, self.$field, $mode); )*
                $( for item in &self.$list_field { define_reserved_block!(@hash ctx, hasher, *item, $list_mode); } )*
            }
        }

        impl ReservedBlock for $block_name {
            fn keyword(&self) -> &'static str { $keyword }
            fn as_any(&self) -> &dyn Any { self }
            fn hash_bytes(&self, ctx: &dyn ResolveContext, hasher: &mut DefaultHasher) {
                self.0.compute_hash(ctx, hasher);
            }
        }

        pub struct $factory_name;
        impl ReservedBlockFactory for $factory_name {
            fn keyword(&self) -> &'static str { $keyword }

            fn parse<'a, 'bump, 'r, A, D, S, const STREAM: bool>(
                &self,
                p: &mut FastParser<'a, 'bump, 'r, A, D, S, STREAM>,
                _bump: &'bump Bump,
            ) -> Result<BlockContainer>
            where
                A: crate::gnosis::scan::types::ScannerAlgo,
                D: crate::point::manager::MutationDriver<'a, S>,
                S: DataStorage<'a>
            {
                let start_offset = p.cursor.offset();
                skip_ws(&mut p.cursor, &p.algo);
                p.err_tok()?; 
                
                let (body_start, body_len) = p.parse_block_body_direct()?;
                p.err_terminator()?;
        
                let mut data = $data_name::default();
                $( let mut $list_field = Vec::new(); )*
        
                for i in 0..body_len {
                    let stmt_id = p.arena.block_data[(body_start + i) as usize];
                    let (kind, r_idx_u32) = p.arena.get_stmt_info(stmt_id);
                    let r_idx = r_idx_u32 as usize;
        
                    if kind == STMT_DEF {
                        let key_id = p.arena.def_keys[r_idx];
                        let body_val = p.arena.def_bodies[r_idx];
                        
                        if false {} 
                        $(
                            else if is_key(p.arena, key_id.0, $key_const) {
                                define_reserved_block!(@extract p, body_val, data.$field, $mode);
                            }
                        )*
                    } else if kind == STMT_LIST {
                        let key_id = p.arena.list_keys[r_idx];
                        if false {}
                        $(
                            else if is_key(p.arena, key_id.0, $list_key_const) {
                                let range = p.arena.list_ranges[r_idx];
                                for k in 0..range.len {
                                    let val_id = p.arena.list_data[(range.start + k) as usize];
                                    $list_field.push(val_id);
                                }
                            }
                        )*
                    }
                }

                $( for val_id in $list_field { define_reserved_block!(@extract_list p, val_id, data.$list_field, $list_mode); } )*

                data.span = Range::new(start_offset, p.cursor.offset() - start_offset);
                $( define_reserved_block!(@validate p, data.$field, $field, data.span, $($req)?); )*

                Ok(BlockContainer::$variant(data))
            }
        }
    };

    
    (@hash $ctx:ident, $hasher:ident, $val:expr, Str) => { if let Some(s) = $ctx.resolve_str($val) { $hasher.update(s); } };
    (@hash $ctx:ident, $hasher:ident, $val:expr, RefStr) => { if let Some(s) = $ctx.resolve_str($val) { $hasher.update(s); } };
    (@hash $ctx:ident, $hasher:ident, $val:expr, Ver) => { if let Some(v) = $ctx.resolve_ver($val) { v.to_string().hash($hasher); } };
    (@hash $ctx:ident, $hasher:ident, $val:expr, Hash) => {};
    
    (@hash $ctx:ident, $hasher:ident, $val:expr, Val) => { $val.0.hash($hasher); };

    (@extract $p:ident, $val:expr, $target:expr, Str) => { if let Some(sid) = $p.get_val_data_id($val, TAG_STR) { $target = StrId(sid); } };
    (@extract $p:ident, $val:expr, $target:expr, Ver) => { 
        let ver_opt = get_val_as_ver($p.arena, $val).cloned();
        if let Some(ver) = ver_opt { $target = $p.arena.put_version(ver); }
    };
    (@extract $p:ident, $val:expr, $target:expr, Hash) => { 
        let hash_opt = get_val_as_hash($p.arena, $val);
        if let Some(h) = hash_opt { $target = $p.arena.put_hash(h); }
    };
    (@extract $p:ident, $val:expr, $target:expr, RefStr) => {
        if let Some(ref_idx) = $p.get_val_data_id($val, TAG_REF) {
            let range_opt = $p.arena.ref_ranges.get(ref_idx as usize).copied();
            if let Some(range) = range_opt {
                if range.len > 0 {
                    if let Some(src_id) = $p.arena.ref_data.get(range.start as usize).copied() { $target = src_id; }
                }
            }
        } else if let Some(sid) = $p.get_val_data_id($val, TAG_STR) { $target = StrId(sid); }
    };
    
    (@extract $p:ident, $val:expr, $target:expr, Val) => { $target = $val; };
    
    (@extract_list $p:ident, $val:expr, $vec:expr, Str) => { if let Some(sid) = $p.get_val_data_id($val, TAG_STR) { $vec.push(StrId(sid)); } };

    (@validate $p:ident, $val:expr, $name:ident, $span:expr, REQUIRED) => {
        if $val.0 == 0 || $val.0 == u32::MAX {
             crate::report!($p.arena, ERR_CHECKER_MISSING_MANDATORY, 0, 0, ($span.start, $span.len));
        }
    };
    (@validate $p:ident, $val:expr, $name:ident, $span:expr,) => {};
}
