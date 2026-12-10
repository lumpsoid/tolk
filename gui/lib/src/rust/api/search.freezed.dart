// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'search.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$SearchResults {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SearchResults);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'SearchResults()';
}


}

/// @nodoc
class $SearchResultsCopyWith<$Res>  {
$SearchResultsCopyWith(SearchResults _, $Res Function(SearchResults) __);
}


/// Adds pattern-matching-related methods to [SearchResults].
extension SearchResultsPatterns on SearchResults {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( SearchResults_Opening value)?  opening,TResult Function( SearchResults_NoPacks value)?  noPacks,TResult Function( SearchResults_Idle value)?  idle,TResult Function( SearchResults_Found value)?  found,TResult Function( SearchResults_Failed value)?  failed,required TResult orElse(),}){
final _that = this;
switch (_that) {
case SearchResults_Opening() when opening != null:
return opening(_that);case SearchResults_NoPacks() when noPacks != null:
return noPacks(_that);case SearchResults_Idle() when idle != null:
return idle(_that);case SearchResults_Found() when found != null:
return found(_that);case SearchResults_Failed() when failed != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( SearchResults_Opening value)  opening,required TResult Function( SearchResults_NoPacks value)  noPacks,required TResult Function( SearchResults_Idle value)  idle,required TResult Function( SearchResults_Found value)  found,required TResult Function( SearchResults_Failed value)  failed,}){
final _that = this;
switch (_that) {
case SearchResults_Opening():
return opening(_that);case SearchResults_NoPacks():
return noPacks(_that);case SearchResults_Idle():
return idle(_that);case SearchResults_Found():
return found(_that);case SearchResults_Failed():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( SearchResults_Opening value)?  opening,TResult? Function( SearchResults_NoPacks value)?  noPacks,TResult? Function( SearchResults_Idle value)?  idle,TResult? Function( SearchResults_Found value)?  found,TResult? Function( SearchResults_Failed value)?  failed,}){
final _that = this;
switch (_that) {
case SearchResults_Opening() when opening != null:
return opening(_that);case SearchResults_NoPacks() when noPacks != null:
return noPacks(_that);case SearchResults_Idle() when idle != null:
return idle(_that);case SearchResults_Found() when found != null:
return found(_that);case SearchResults_Failed() when failed != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  opening,TResult Function()?  noPacks,TResult Function()?  idle,TResult Function( List<SearchHit> hits)?  found,TResult Function( String message)?  failed,required TResult orElse(),}) {final _that = this;
switch (_that) {
case SearchResults_Opening() when opening != null:
return opening();case SearchResults_NoPacks() when noPacks != null:
return noPacks();case SearchResults_Idle() when idle != null:
return idle();case SearchResults_Found() when found != null:
return found(_that.hits);case SearchResults_Failed() when failed != null:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  opening,required TResult Function()  noPacks,required TResult Function()  idle,required TResult Function( List<SearchHit> hits)  found,required TResult Function( String message)  failed,}) {final _that = this;
switch (_that) {
case SearchResults_Opening():
return opening();case SearchResults_NoPacks():
return noPacks();case SearchResults_Idle():
return idle();case SearchResults_Found():
return found(_that.hits);case SearchResults_Failed():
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  opening,TResult? Function()?  noPacks,TResult? Function()?  idle,TResult? Function( List<SearchHit> hits)?  found,TResult? Function( String message)?  failed,}) {final _that = this;
switch (_that) {
case SearchResults_Opening() when opening != null:
return opening();case SearchResults_NoPacks() when noPacks != null:
return noPacks();case SearchResults_Idle() when idle != null:
return idle();case SearchResults_Found() when found != null:
return found(_that.hits);case SearchResults_Failed() when failed != null:
return failed(_that.message);case _:
  return null;

}
}

}

/// @nodoc


class SearchResults_Opening extends SearchResults {
  const SearchResults_Opening(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SearchResults_Opening);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'SearchResults.opening()';
}


}




/// @nodoc


class SearchResults_NoPacks extends SearchResults {
  const SearchResults_NoPacks(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SearchResults_NoPacks);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'SearchResults.noPacks()';
}


}




/// @nodoc


class SearchResults_Idle extends SearchResults {
  const SearchResults_Idle(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SearchResults_Idle);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'SearchResults.idle()';
}


}




/// @nodoc


class SearchResults_Found extends SearchResults {
  const SearchResults_Found({required  List<SearchHit> hits}): _hits = hits,super._();
  

 final  List<SearchHit> _hits;
 List<SearchHit> get hits {
  if (_hits is EqualUnmodifiableListView) return _hits;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_hits);
}


/// Create a copy of SearchResults
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$SearchResults_FoundCopyWith<SearchResults_Found> get copyWith => _$SearchResults_FoundCopyWithImpl<SearchResults_Found>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SearchResults_Found&&const DeepCollectionEquality().equals(other.hits, _hits));
}


@override
int get hashCode {
    return Object.hash(runtimeType,const DeepCollectionEquality().hash(_hits));
}

@override
String toString() {
    return 'SearchResults.found(hits: $hits)';
}


}

/// @nodoc
abstract mixin class $SearchResults_FoundCopyWith<$Res> implements $SearchResultsCopyWith<$Res> {
  factory $SearchResults_FoundCopyWith(SearchResults_Found value, $Res Function(SearchResults_Found) _then) = _$SearchResults_FoundCopyWithImpl;
@useResult
$Res call({
 List<SearchHit> hits
});




}
/// @nodoc
class _$SearchResults_FoundCopyWithImpl<$Res>
    implements $SearchResults_FoundCopyWith<$Res> {
  _$SearchResults_FoundCopyWithImpl(this._self, this._then);

  final SearchResults_Found _self;
  final $Res Function(SearchResults_Found) _then;

/// Create a copy of SearchResults
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? hits = null,}) {
  return _then(SearchResults_Found(
hits: null == hits ? _self._hits : hits // ignore: cast_nullable_to_non_nullable
as List<SearchHit>,
  ));
}


}

/// @nodoc


class SearchResults_Failed extends SearchResults {
  const SearchResults_Failed({required this.message}): super._();
  

 final  String message;

/// Create a copy of SearchResults
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$SearchResults_FailedCopyWith<SearchResults_Failed> get copyWith => _$SearchResults_FailedCopyWithImpl<SearchResults_Failed>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is SearchResults_Failed&&(identical(other.message, message) || other.message == message));
}


@override
int get hashCode {
    return Object.hash(runtimeType,message);
}

@override
String toString() {
    return 'SearchResults.failed(message: $message)';
}


}

/// @nodoc
abstract mixin class $SearchResults_FailedCopyWith<$Res> implements $SearchResultsCopyWith<$Res> {
  factory $SearchResults_FailedCopyWith(SearchResults_Failed value, $Res Function(SearchResults_Failed) _then) = _$SearchResults_FailedCopyWithImpl;
@useResult
$Res call({
 String message
});




}
/// @nodoc
class _$SearchResults_FailedCopyWithImpl<$Res>
    implements $SearchResults_FailedCopyWith<$Res> {
  _$SearchResults_FailedCopyWithImpl(this._self, this._then);

  final SearchResults_Failed _self;
  final $Res Function(SearchResults_Failed) _then;

/// Create a copy of SearchResults
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? message = null,}) {
  return _then(SearchResults_Failed(
message: null == message ? _self.message : message // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
