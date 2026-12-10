// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'packs.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$CatalogStatus {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is CatalogStatus);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'CatalogStatus()';
}


}

/// @nodoc
class $CatalogStatusCopyWith<$Res>  {
$CatalogStatusCopyWith(CatalogStatus _, $Res Function(CatalogStatus) __);
}


/// Adds pattern-matching-related methods to [CatalogStatus].
extension CatalogStatusPatterns on CatalogStatus {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( CatalogStatus_Idle value)?  idle,TResult Function( CatalogStatus_Loading value)?  loading,TResult Function( CatalogStatus_Loaded value)?  loaded,TResult Function( CatalogStatus_Failed value)?  failed,TResult Function( CatalogStatus_Unsupported value)?  unsupported,required TResult orElse(),}){
final _that = this;
switch (_that) {
case CatalogStatus_Idle() when idle != null:
return idle(_that);case CatalogStatus_Loading() when loading != null:
return loading(_that);case CatalogStatus_Loaded() when loaded != null:
return loaded(_that);case CatalogStatus_Failed() when failed != null:
return failed(_that);case CatalogStatus_Unsupported() when unsupported != null:
return unsupported(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( CatalogStatus_Idle value)  idle,required TResult Function( CatalogStatus_Loading value)  loading,required TResult Function( CatalogStatus_Loaded value)  loaded,required TResult Function( CatalogStatus_Failed value)  failed,required TResult Function( CatalogStatus_Unsupported value)  unsupported,}){
final _that = this;
switch (_that) {
case CatalogStatus_Idle():
return idle(_that);case CatalogStatus_Loading():
return loading(_that);case CatalogStatus_Loaded():
return loaded(_that);case CatalogStatus_Failed():
return failed(_that);case CatalogStatus_Unsupported():
return unsupported(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( CatalogStatus_Idle value)?  idle,TResult? Function( CatalogStatus_Loading value)?  loading,TResult? Function( CatalogStatus_Loaded value)?  loaded,TResult? Function( CatalogStatus_Failed value)?  failed,TResult? Function( CatalogStatus_Unsupported value)?  unsupported,}){
final _that = this;
switch (_that) {
case CatalogStatus_Idle() when idle != null:
return idle(_that);case CatalogStatus_Loading() when loading != null:
return loading(_that);case CatalogStatus_Loaded() when loaded != null:
return loaded(_that);case CatalogStatus_Failed() when failed != null:
return failed(_that);case CatalogStatus_Unsupported() when unsupported != null:
return unsupported(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  idle,TResult Function()?  loading,TResult Function()?  loaded,TResult Function( String message)?  failed,TResult Function()?  unsupported,required TResult orElse(),}) {final _that = this;
switch (_that) {
case CatalogStatus_Idle() when idle != null:
return idle();case CatalogStatus_Loading() when loading != null:
return loading();case CatalogStatus_Loaded() when loaded != null:
return loaded();case CatalogStatus_Failed() when failed != null:
return failed(_that.message);case CatalogStatus_Unsupported() when unsupported != null:
return unsupported();case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  idle,required TResult Function()  loading,required TResult Function()  loaded,required TResult Function( String message)  failed,required TResult Function()  unsupported,}) {final _that = this;
switch (_that) {
case CatalogStatus_Idle():
return idle();case CatalogStatus_Loading():
return loading();case CatalogStatus_Loaded():
return loaded();case CatalogStatus_Failed():
return failed(_that.message);case CatalogStatus_Unsupported():
return unsupported();}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  idle,TResult? Function()?  loading,TResult? Function()?  loaded,TResult? Function( String message)?  failed,TResult? Function()?  unsupported,}) {final _that = this;
switch (_that) {
case CatalogStatus_Idle() when idle != null:
return idle();case CatalogStatus_Loading() when loading != null:
return loading();case CatalogStatus_Loaded() when loaded != null:
return loaded();case CatalogStatus_Failed() when failed != null:
return failed(_that.message);case CatalogStatus_Unsupported() when unsupported != null:
return unsupported();case _:
  return null;

}
}

}

/// @nodoc


class CatalogStatus_Idle extends CatalogStatus {
  const CatalogStatus_Idle(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is CatalogStatus_Idle);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'CatalogStatus.idle()';
}


}




/// @nodoc


class CatalogStatus_Loading extends CatalogStatus {
  const CatalogStatus_Loading(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is CatalogStatus_Loading);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'CatalogStatus.loading()';
}


}




/// @nodoc


class CatalogStatus_Loaded extends CatalogStatus {
  const CatalogStatus_Loaded(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is CatalogStatus_Loaded);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'CatalogStatus.loaded()';
}


}




/// @nodoc


class CatalogStatus_Failed extends CatalogStatus {
  const CatalogStatus_Failed({required this.message}): super._();
  

 final  String message;

/// Create a copy of CatalogStatus
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CatalogStatus_FailedCopyWith<CatalogStatus_Failed> get copyWith => _$CatalogStatus_FailedCopyWithImpl<CatalogStatus_Failed>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is CatalogStatus_Failed&&(identical(other.message, message) || other.message == message));
}


@override
int get hashCode {
    return Object.hash(runtimeType,message);
}

@override
String toString() {
    return 'CatalogStatus.failed(message: $message)';
}


}

/// @nodoc
abstract mixin class $CatalogStatus_FailedCopyWith<$Res> implements $CatalogStatusCopyWith<$Res> {
  factory $CatalogStatus_FailedCopyWith(CatalogStatus_Failed value, $Res Function(CatalogStatus_Failed) _then) = _$CatalogStatus_FailedCopyWithImpl;
@useResult
$Res call({
 String message
});




}
/// @nodoc
class _$CatalogStatus_FailedCopyWithImpl<$Res>
    implements $CatalogStatus_FailedCopyWith<$Res> {
  _$CatalogStatus_FailedCopyWithImpl(this._self, this._then);

  final CatalogStatus_Failed _self;
  final $Res Function(CatalogStatus_Failed) _then;

/// Create a copy of CatalogStatus
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? message = null,}) {
  return _then(CatalogStatus_Failed(
message: null == message ? _self.message : message // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class CatalogStatus_Unsupported extends CatalogStatus {
  const CatalogStatus_Unsupported(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is CatalogStatus_Unsupported);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'CatalogStatus.unsupported()';
}


}




/// @nodoc
mixin _$PackState {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is PackState);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'PackState()';
}


}

/// @nodoc
class $PackStateCopyWith<$Res>  {
$PackStateCopyWith(PackState _, $Res Function(PackState) __);
}


/// Adds pattern-matching-related methods to [PackState].
extension PackStatePatterns on PackState {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( PackState_Available value)?  available,TResult Function( PackState_Downloading value)?  downloading,TResult Function( PackState_Installed value)?  installed,TResult Function( PackState_UpdateAvailable value)?  updateAvailable,TResult Function( PackState_Unreadable value)?  unreadable,required TResult orElse(),}){
final _that = this;
switch (_that) {
case PackState_Available() when available != null:
return available(_that);case PackState_Downloading() when downloading != null:
return downloading(_that);case PackState_Installed() when installed != null:
return installed(_that);case PackState_UpdateAvailable() when updateAvailable != null:
return updateAvailable(_that);case PackState_Unreadable() when unreadable != null:
return unreadable(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( PackState_Available value)  available,required TResult Function( PackState_Downloading value)  downloading,required TResult Function( PackState_Installed value)  installed,required TResult Function( PackState_UpdateAvailable value)  updateAvailable,required TResult Function( PackState_Unreadable value)  unreadable,}){
final _that = this;
switch (_that) {
case PackState_Available():
return available(_that);case PackState_Downloading():
return downloading(_that);case PackState_Installed():
return installed(_that);case PackState_UpdateAvailable():
return updateAvailable(_that);case PackState_Unreadable():
return unreadable(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( PackState_Available value)?  available,TResult? Function( PackState_Downloading value)?  downloading,TResult? Function( PackState_Installed value)?  installed,TResult? Function( PackState_UpdateAvailable value)?  updateAvailable,TResult? Function( PackState_Unreadable value)?  unreadable,}){
final _that = this;
switch (_that) {
case PackState_Available() when available != null:
return available(_that);case PackState_Downloading() when downloading != null:
return downloading(_that);case PackState_Installed() when installed != null:
return installed(_that);case PackState_UpdateAvailable() when updateAvailable != null:
return updateAvailable(_that);case PackState_Unreadable() when unreadable != null:
return unreadable(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  available,TResult Function( int percent)?  downloading,TResult Function()?  installed,TResult Function()?  updateAvailable,TResult Function( String reason)?  unreadable,required TResult orElse(),}) {final _that = this;
switch (_that) {
case PackState_Available() when available != null:
return available();case PackState_Downloading() when downloading != null:
return downloading(_that.percent);case PackState_Installed() when installed != null:
return installed();case PackState_UpdateAvailable() when updateAvailable != null:
return updateAvailable();case PackState_Unreadable() when unreadable != null:
return unreadable(_that.reason);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  available,required TResult Function( int percent)  downloading,required TResult Function()  installed,required TResult Function()  updateAvailable,required TResult Function( String reason)  unreadable,}) {final _that = this;
switch (_that) {
case PackState_Available():
return available();case PackState_Downloading():
return downloading(_that.percent);case PackState_Installed():
return installed();case PackState_UpdateAvailable():
return updateAvailable();case PackState_Unreadable():
return unreadable(_that.reason);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  available,TResult? Function( int percent)?  downloading,TResult? Function()?  installed,TResult? Function()?  updateAvailable,TResult? Function( String reason)?  unreadable,}) {final _that = this;
switch (_that) {
case PackState_Available() when available != null:
return available();case PackState_Downloading() when downloading != null:
return downloading(_that.percent);case PackState_Installed() when installed != null:
return installed();case PackState_UpdateAvailable() when updateAvailable != null:
return updateAvailable();case PackState_Unreadable() when unreadable != null:
return unreadable(_that.reason);case _:
  return null;

}
}

}

/// @nodoc


class PackState_Available extends PackState {
  const PackState_Available(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is PackState_Available);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'PackState.available()';
}


}




/// @nodoc


class PackState_Downloading extends PackState {
  const PackState_Downloading({required this.percent}): super._();
  

 final  int percent;

/// Create a copy of PackState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$PackState_DownloadingCopyWith<PackState_Downloading> get copyWith => _$PackState_DownloadingCopyWithImpl<PackState_Downloading>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is PackState_Downloading&&(identical(other.percent, percent) || other.percent == percent));
}


@override
int get hashCode {
    return Object.hash(runtimeType,percent);
}

@override
String toString() {
    return 'PackState.downloading(percent: $percent)';
}


}

/// @nodoc
abstract mixin class $PackState_DownloadingCopyWith<$Res> implements $PackStateCopyWith<$Res> {
  factory $PackState_DownloadingCopyWith(PackState_Downloading value, $Res Function(PackState_Downloading) _then) = _$PackState_DownloadingCopyWithImpl;
@useResult
$Res call({
 int percent
});




}
/// @nodoc
class _$PackState_DownloadingCopyWithImpl<$Res>
    implements $PackState_DownloadingCopyWith<$Res> {
  _$PackState_DownloadingCopyWithImpl(this._self, this._then);

  final PackState_Downloading _self;
  final $Res Function(PackState_Downloading) _then;

/// Create a copy of PackState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? percent = null,}) {
  return _then(PackState_Downloading(
percent: null == percent ? _self.percent : percent // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc


class PackState_Installed extends PackState {
  const PackState_Installed(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is PackState_Installed);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'PackState.installed()';
}


}




/// @nodoc


class PackState_UpdateAvailable extends PackState {
  const PackState_UpdateAvailable(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is PackState_UpdateAvailable);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'PackState.updateAvailable()';
}


}




/// @nodoc


class PackState_Unreadable extends PackState {
  const PackState_Unreadable({required this.reason}): super._();
  

 final  String reason;

/// Create a copy of PackState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$PackState_UnreadableCopyWith<PackState_Unreadable> get copyWith => _$PackState_UnreadableCopyWithImpl<PackState_Unreadable>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is PackState_Unreadable&&(identical(other.reason, reason) || other.reason == reason));
}


@override
int get hashCode {
    return Object.hash(runtimeType,reason);
}

@override
String toString() {
    return 'PackState.unreadable(reason: $reason)';
}


}

/// @nodoc
abstract mixin class $PackState_UnreadableCopyWith<$Res> implements $PackStateCopyWith<$Res> {
  factory $PackState_UnreadableCopyWith(PackState_Unreadable value, $Res Function(PackState_Unreadable) _then) = _$PackState_UnreadableCopyWithImpl;
@useResult
$Res call({
 String reason
});




}
/// @nodoc
class _$PackState_UnreadableCopyWithImpl<$Res>
    implements $PackState_UnreadableCopyWith<$Res> {
  _$PackState_UnreadableCopyWithImpl(this._self, this._then);

  final PackState_Unreadable _self;
  final $Res Function(PackState_Unreadable) _then;

/// Create a copy of PackState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? reason = null,}) {
  return _then(PackState_Unreadable(
reason: null == reason ? _self.reason : reason // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
