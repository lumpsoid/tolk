// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'history.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$HistoryView {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is HistoryView);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'HistoryView()';
}


}

/// @nodoc
class $HistoryViewCopyWith<$Res>  {
$HistoryViewCopyWith(HistoryView _, $Res Function(HistoryView) __);
}


/// Adds pattern-matching-related methods to [HistoryView].
extension HistoryViewPatterns on HistoryView {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( HistoryView_Listed value)?  listed,TResult Function( HistoryView_Failed value)?  failed,required TResult orElse(),}){
final _that = this;
switch (_that) {
case HistoryView_Listed() when listed != null:
return listed(_that);case HistoryView_Failed() when failed != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( HistoryView_Listed value)  listed,required TResult Function( HistoryView_Failed value)  failed,}){
final _that = this;
switch (_that) {
case HistoryView_Listed():
return listed(_that);case HistoryView_Failed():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( HistoryView_Listed value)?  listed,TResult? Function( HistoryView_Failed value)?  failed,}){
final _that = this;
switch (_that) {
case HistoryView_Listed() when listed != null:
return listed(_that);case HistoryView_Failed() when failed != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( List<HistoryItem> items)?  listed,TResult Function( String message)?  failed,required TResult orElse(),}) {final _that = this;
switch (_that) {
case HistoryView_Listed() when listed != null:
return listed(_that.items);case HistoryView_Failed() when failed != null:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( List<HistoryItem> items)  listed,required TResult Function( String message)  failed,}) {final _that = this;
switch (_that) {
case HistoryView_Listed():
return listed(_that.items);case HistoryView_Failed():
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( List<HistoryItem> items)?  listed,TResult? Function( String message)?  failed,}) {final _that = this;
switch (_that) {
case HistoryView_Listed() when listed != null:
return listed(_that.items);case HistoryView_Failed() when failed != null:
return failed(_that.message);case _:
  return null;

}
}

}

/// @nodoc


class HistoryView_Listed extends HistoryView {
  const HistoryView_Listed({required  List<HistoryItem> items}): _items = items,super._();
  

 final  List<HistoryItem> _items;
 List<HistoryItem> get items {
  if (_items is EqualUnmodifiableListView) return _items;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_items);
}


/// Create a copy of HistoryView
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$HistoryView_ListedCopyWith<HistoryView_Listed> get copyWith => _$HistoryView_ListedCopyWithImpl<HistoryView_Listed>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is HistoryView_Listed&&const DeepCollectionEquality().equals(other.items, _items));
}


@override
int get hashCode {
    return Object.hash(runtimeType,const DeepCollectionEquality().hash(_items));
}

@override
String toString() {
    return 'HistoryView.listed(items: $items)';
}


}

/// @nodoc
abstract mixin class $HistoryView_ListedCopyWith<$Res> implements $HistoryViewCopyWith<$Res> {
  factory $HistoryView_ListedCopyWith(HistoryView_Listed value, $Res Function(HistoryView_Listed) _then) = _$HistoryView_ListedCopyWithImpl;
@useResult
$Res call({
 List<HistoryItem> items
});




}
/// @nodoc
class _$HistoryView_ListedCopyWithImpl<$Res>
    implements $HistoryView_ListedCopyWith<$Res> {
  _$HistoryView_ListedCopyWithImpl(this._self, this._then);

  final HistoryView_Listed _self;
  final $Res Function(HistoryView_Listed) _then;

/// Create a copy of HistoryView
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? items = null,}) {
  return _then(HistoryView_Listed(
items: null == items ? _self._items : items // ignore: cast_nullable_to_non_nullable
as List<HistoryItem>,
  ));
}


}

/// @nodoc


class HistoryView_Failed extends HistoryView {
  const HistoryView_Failed({required this.message}): super._();
  

 final  String message;

/// Create a copy of HistoryView
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$HistoryView_FailedCopyWith<HistoryView_Failed> get copyWith => _$HistoryView_FailedCopyWithImpl<HistoryView_Failed>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is HistoryView_Failed&&(identical(other.message, message) || other.message == message));
}


@override
int get hashCode {
    return Object.hash(runtimeType,message);
}

@override
String toString() {
    return 'HistoryView.failed(message: $message)';
}


}

/// @nodoc
abstract mixin class $HistoryView_FailedCopyWith<$Res> implements $HistoryViewCopyWith<$Res> {
  factory $HistoryView_FailedCopyWith(HistoryView_Failed value, $Res Function(HistoryView_Failed) _then) = _$HistoryView_FailedCopyWithImpl;
@useResult
$Res call({
 String message
});




}
/// @nodoc
class _$HistoryView_FailedCopyWithImpl<$Res>
    implements $HistoryView_FailedCopyWith<$Res> {
  _$HistoryView_FailedCopyWithImpl(this._self, this._then);

  final HistoryView_Failed _self;
  final $Res Function(HistoryView_Failed) _then;

/// Create a copy of HistoryView
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? message = null,}) {
  return _then(HistoryView_Failed(
message: null == message ? _self.message : message // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
