// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'entry.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$EntryContent {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EntryContent);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'EntryContent()';
}


}

/// @nodoc
class $EntryContentCopyWith<$Res>  {
$EntryContentCopyWith(EntryContent _, $Res Function(EntryContent) __);
}


/// Adds pattern-matching-related methods to [EntryContent].
extension EntryContentPatterns on EntryContent {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( EntryContent_Shown value)?  shown,TResult Function( EntryContent_Missing value)?  missing,TResult Function( EntryContent_Failed value)?  failed,required TResult orElse(),}){
final _that = this;
switch (_that) {
case EntryContent_Shown() when shown != null:
return shown(_that);case EntryContent_Missing() when missing != null:
return missing(_that);case EntryContent_Failed() when failed != null:
return failed(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( EntryContent_Shown value)  shown,required TResult Function( EntryContent_Missing value)  missing,required TResult Function( EntryContent_Failed value)  failed,}){
final _that = this;
switch (_that) {
case EntryContent_Shown():
return shown(_that);case EntryContent_Missing():
return missing(_that);case EntryContent_Failed():
return failed(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( EntryContent_Shown value)?  shown,TResult? Function( EntryContent_Missing value)?  missing,TResult? Function( EntryContent_Failed value)?  failed,}){
final _that = this;
switch (_that) {
case EntryContent_Shown() when shown != null:
return shown(_that);case EntryContent_Missing() when missing != null:
return missing(_that);case EntryContent_Failed() when failed != null:
return failed(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( EntryView entry)?  shown,TResult Function()?  missing,TResult Function( String message)?  failed,required TResult orElse(),}) {final _that = this;
switch (_that) {
case EntryContent_Shown() when shown != null:
return shown(_that.entry);case EntryContent_Missing() when missing != null:
return missing();case EntryContent_Failed() when failed != null:
return failed(_that.message);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( EntryView entry)  shown,required TResult Function()  missing,required TResult Function( String message)  failed,}) {final _that = this;
switch (_that) {
case EntryContent_Shown():
return shown(_that.entry);case EntryContent_Missing():
return missing();case EntryContent_Failed():
return failed(_that.message);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( EntryView entry)?  shown,TResult? Function()?  missing,TResult? Function( String message)?  failed,}) {final _that = this;
switch (_that) {
case EntryContent_Shown() when shown != null:
return shown(_that.entry);case EntryContent_Missing() when missing != null:
return missing();case EntryContent_Failed() when failed != null:
return failed(_that.message);case _:
  return null;

}
}

}

/// @nodoc


class EntryContent_Shown extends EntryContent {
  const EntryContent_Shown({required this.entry}): super._();
  

 final  EntryView entry;

/// Create a copy of EntryContent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EntryContent_ShownCopyWith<EntryContent_Shown> get copyWith => _$EntryContent_ShownCopyWithImpl<EntryContent_Shown>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EntryContent_Shown&&(identical(other.entry, entry) || other.entry == entry));
}


@override
int get hashCode {
    return Object.hash(runtimeType,entry);
}

@override
String toString() {
    return 'EntryContent.shown(entry: $entry)';
}


}

/// @nodoc
abstract mixin class $EntryContent_ShownCopyWith<$Res> implements $EntryContentCopyWith<$Res> {
  factory $EntryContent_ShownCopyWith(EntryContent_Shown value, $Res Function(EntryContent_Shown) _then) = _$EntryContent_ShownCopyWithImpl;
@useResult
$Res call({
 EntryView entry
});




}
/// @nodoc
class _$EntryContent_ShownCopyWithImpl<$Res>
    implements $EntryContent_ShownCopyWith<$Res> {
  _$EntryContent_ShownCopyWithImpl(this._self, this._then);

  final EntryContent_Shown _self;
  final $Res Function(EntryContent_Shown) _then;

/// Create a copy of EntryContent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? entry = null,}) {
  return _then(EntryContent_Shown(
entry: null == entry ? _self.entry : entry // ignore: cast_nullable_to_non_nullable
as EntryView,
  ));
}


}

/// @nodoc


class EntryContent_Missing extends EntryContent {
  const EntryContent_Missing(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EntryContent_Missing);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'EntryContent.missing()';
}


}




/// @nodoc


class EntryContent_Failed extends EntryContent {
  const EntryContent_Failed({required this.message}): super._();
  

 final  String message;

/// Create a copy of EntryContent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EntryContent_FailedCopyWith<EntryContent_Failed> get copyWith => _$EntryContent_FailedCopyWithImpl<EntryContent_Failed>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EntryContent_Failed&&(identical(other.message, message) || other.message == message));
}


@override
int get hashCode {
    return Object.hash(runtimeType,message);
}

@override
String toString() {
    return 'EntryContent.failed(message: $message)';
}


}

/// @nodoc
abstract mixin class $EntryContent_FailedCopyWith<$Res> implements $EntryContentCopyWith<$Res> {
  factory $EntryContent_FailedCopyWith(EntryContent_Failed value, $Res Function(EntryContent_Failed) _then) = _$EntryContent_FailedCopyWithImpl;
@useResult
$Res call({
 String message
});




}
/// @nodoc
class _$EntryContent_FailedCopyWithImpl<$Res>
    implements $EntryContent_FailedCopyWith<$Res> {
  _$EntryContent_FailedCopyWithImpl(this._self, this._then);

  final EntryContent_Failed _self;
  final $Res Function(EntryContent_Failed) _then;

/// Create a copy of EntryContent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? message = null,}) {
  return _then(EntryContent_Failed(
message: null == message ? _self.message : message // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
