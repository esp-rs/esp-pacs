use core::marker;
#[doc = " Generic peripheral accessor"]
pub struct Periph<RB, const A: usize> {
    _marker: marker::PhantomData<RB>,
}
unsafe impl<RB, const A: usize> Send for Periph<RB, A> {}
impl<RB, const A: usize> Periph<RB, A> {
    #[doc = " Base address of the register block"]
    pub const ADDRESS: usize = A;
    #[doc = " Steal an instance of this peripheral"]
    #[doc = ""]
    #[doc = " # Safety"]
    #[doc = ""]
    #[doc = " Ensure that the new instance of the peripheral cannot be used in a way"]
    #[doc = " that may race with any existing instances, for example by only"]
    #[doc = " accessing read-only or write-only registers, or by consuming the"]
    #[doc = " original peripheral and using critical sections to coordinate"]
    #[doc = " access between multiple new instances."]
    #[doc = ""]
    #[doc = " Additionally, other software such as HALs may rely on only one"]
    #[doc = " peripheral instance existing to ensure memory safety; ensure"]
    #[doc = " no stolen instances are passed to such software."]
    pub unsafe fn steal() -> Self {
        Self {
            _marker: marker::PhantomData,
        }
    }
}
#[doc = " Raw register type (`u8`, `u16`, `u32`, ...)"]
pub trait RawReg:
    Copy
    + From<bool>
    + core::ops::BitOr<Output = Self>
    + core::ops::BitAnd<Output = Self>
    + core::ops::BitOrAssign
    + core::ops::BitAndAssign
    + core::ops::Not<Output = Self>
    + core::ops::Shl<u8, Output = Self>
    + core::ops::Shr<u8, Output = Self>
{
    #[doc = " Mask for bits of width `WI`"]
    fn mask<const WI: u8>() -> Self;
    #[doc = " `0`"]
    const ZERO: Self;
    #[doc = " `1`"]
    const ONE: Self;
}
macro_rules! raw_reg {
    ($ U : ty , $ size : literal , $ mask : ident) => {
        impl RawReg for $U {
            #[inline(always)]
            fn mask<const WI: u8>() -> Self {
                $mask::<WI>()
            }
            const ZERO: Self = 0;
            const ONE: Self = 1;
        }
        const fn $mask<const WI: u8>() -> $U {
            <$U>::MAX >> ($size - WI)
        }
        impl FieldSpec for $U {
            type Ux = $U;
        }
    };
}
raw_reg!(u8, 8, mask_u8);
raw_reg!(u16, 16, mask_u16);
raw_reg!(u32, 32, mask_u32);
raw_reg!(u64, 64, mask_u64);
#[doc = " Access marker of read-only registers"]
pub struct ReadOnly;
#[doc = " Access marker of write-only registers"]
pub struct WriteOnly;
#[doc = " Access marker of read-write registers"]
pub struct ReadWrite;
#[doc = " Implemented by the access markers of readable registers."]
#[doc = ""]
#[doc = " Readable registers have the `read` method. Registers that are also writable have `modify`."]
pub trait Read {}
#[doc = " Implemented by the access markers of writable registers."]
#[doc = ""]
#[doc = " Writable registers have the `write`, `write_with_zero` and `reset` methods."]
pub trait Write {}
impl Read for ReadOnly {}
impl Read for ReadWrite {}
impl Write for WriteOnly {}
impl Write for ReadWrite {}
#[doc = " Describes a register."]
#[doc = ""]
#[doc = " # Safety"]
#[doc = ""]
#[doc = " `R` and `W` must be `#[repr(transparent)]` wrappers around `Ux`, or `()` if the register"]
#[doc = " cannot be read or written."]
pub unsafe trait RegisterSpec {
    #[doc = " Raw register type (`u8`, `u16`, `u32`, ...)."]
    type Ux: RawReg;
    #[doc = " Access marker: [`ReadOnly`], [`WriteOnly`] or [`ReadWrite`]."]
    type Access;
    #[doc = " Register reader"]
    type R;
    #[doc = " Register writer"]
    type W;
    #[doc = " Reset value of the register."]
    #[doc = ""]
    #[doc = " This value is the initial value for the `write` method. It can also be directly written to"]
    #[doc = " the register by using the `reset` method."]
    const RESET_VALUE: Self::Ux = Self::Ux::ZERO;
    #[doc = " Specifies the register bits that are not changed if you pass `1` and are changed if you pass `0`"]
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = Self::Ux::ZERO;
    #[doc = " Specifies the register bits that are not changed if you pass `0` and are changed if you pass `1`"]
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = Self::Ux::ZERO;
    #[doc = " Writes raw bits to a register writer, like `W::bits` does for a known register."]
    #[doc = ""]
    #[doc = " # Safety"]
    #[doc = ""]
    #[doc = " Passing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    unsafe fn set_bits(w: &mut Self::W, bits: Self::Ux)
    where
        Self: Sized,
        Self::Access: Write,
    {
        *writer_bits_mut::<Self>(w) = bits;
    }
}
#[doc = " Raw field type"]
pub trait FieldSpec: Sized {
    #[doc = " Raw field type (`u8`, `u16`, `u32`, ...)."]
    type Ux: Copy + core::fmt::Debug + PartialEq + From<Self>;
}
#[doc = " Marker for fields with fixed values"]
pub trait IsEnum: FieldSpec {}
#[inline(always)]
fn reader<REG: RegisterSpec>(bits: REG::Ux) -> REG::R {
    unsafe { core::mem::transmute_copy(&bits) }
}
#[inline(always)]
fn writer<REG: RegisterSpec>(bits: REG::Ux) -> REG::W {
    unsafe { core::mem::transmute_copy(&bits) }
}
#[inline(always)]
fn writer_bits<REG: RegisterSpec>(w: &REG::W) -> REG::Ux {
    unsafe { core::mem::transmute_copy(w) }
}
#[inline(always)]
fn writer_bits_mut<REG: RegisterSpec>(w: &mut REG::W) -> &mut REG::Ux {
    unsafe { &mut *(w as *mut REG::W).cast::<REG::Ux>() }
}
#[doc(hidden)]
pub mod raw;
#[doc = " Field reader."]
#[doc = ""]
#[doc = " Result of the `read` methods of fields."]
pub type FieldReader<FI = u8> = raw::FieldReader<FI>;
#[doc = " Bit-wise field reader"]
pub type BitReader<FI = bool> = raw::BitReader<FI>;
impl<FI: FieldSpec> FieldReader<FI> {
    #[doc = " Reads raw bits from field."]
    #[inline(always)]
    pub const fn bits(&self) -> FI::Ux {
        self.bits
    }
}
impl<FI: FieldSpec> core::fmt::Debug for FieldReader<FI> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(&self.bits, f)
    }
}
impl<FI> PartialEq<FI> for FieldReader<FI>
where
    FI: FieldSpec + Copy,
{
    #[inline(always)]
    fn eq(&self, other: &FI) -> bool {
        self.bits.eq(&FI::Ux::from(*other))
    }
}
impl<FI> PartialEq<FI> for BitReader<FI>
where
    FI: Copy,
    bool: From<FI>,
{
    #[inline(always)]
    fn eq(&self, other: &FI) -> bool {
        self.bits.eq(&bool::from(*other))
    }
}
impl<FI> BitReader<FI> {
    #[doc = " Value of the field as raw bits."]
    #[inline(always)]
    pub const fn bit(&self) -> bool {
        self.bits
    }
    #[doc = " Returns `true` if the bit is clear (0)."]
    #[inline(always)]
    pub const fn bit_is_clear(&self) -> bool {
        !self.bit()
    }
    #[doc = " Returns `true` if the bit is set (1)."]
    #[inline(always)]
    pub const fn bit_is_set(&self) -> bool {
        self.bit()
    }
}
impl<FI> core::fmt::Debug for BitReader<FI> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(&self.bits, f)
    }
}
#[doc = " Marker for register/field writers which can take any value of specified width"]
pub struct Safe;
#[doc = " You should check that value is allowed to pass to register/field writer marked with this"]
pub struct Unsafe;
#[doc = " Marker for field writers are safe to write in specified inclusive range"]
pub struct Range<const MIN: u64, const MAX: u64>;
#[doc = " Marker for field writers are safe to write in specified inclusive range"]
pub struct RangeFrom<const MIN: u64>;
#[doc = " Marker for field writers are safe to write in specified inclusive range"]
pub struct RangeTo<const MAX: u64>;
#[doc = " Write field Proxy"]
pub type FieldWriter<'a, REG, const WI: u8, FI = u8, Safety = Unsafe> =
    raw::FieldWriter<'a, REG, WI, FI, Safety>;
impl<REG, const WI: u8, FI, Safety> FieldWriter<'_, REG, WI, FI, Safety>
where
    REG: RegisterSpec,
    FI: FieldSpec,
{
    #[doc = " Field width"]
    pub const WIDTH: u8 = WI;
    #[doc = " Field width"]
    #[inline(always)]
    pub const fn width(&self) -> u8 {
        WI
    }
    #[doc = " Field offset"]
    #[inline(always)]
    pub const fn offset(&self) -> u8 {
        self.o
    }
}
impl<'a, REG, const WI: u8, FI, Safety> FieldWriter<'a, REG, WI, FI, Safety>
where
    REG: RegisterSpec,
    FI: FieldSpec,
    REG::Ux: From<FI::Ux>,
{
    #[doc = " Writes raw bits to the field"]
    #[doc = ""]
    #[doc = " # Safety"]
    #[doc = ""]
    #[doc = " Passing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(self, value: FI::Ux) -> &'a mut REG::W {
        let bits = writer_bits_mut::<REG>(self.w);
        *bits &= !(REG::Ux::mask::<WI>() << self.o);
        *bits |= (REG::Ux::from(value) & REG::Ux::mask::<WI>()) << self.o;
        self.w
    }
}
impl<'a, REG, const WI: u8, FI> FieldWriter<'a, REG, WI, FI, Safe>
where
    REG: RegisterSpec,
    FI: FieldSpec,
    REG::Ux: From<FI::Ux>,
{
    #[doc = " Writes raw bits to the field"]
    #[inline(always)]
    pub fn set(self, value: FI::Ux) -> &'a mut REG::W {
        unsafe { self.bits(value) }
    }
}
impl<'a, REG, const WI: u8, FI, const MIN: u64, const MAX: u64>
    FieldWriter<'a, REG, WI, FI, Range<MIN, MAX>>
where
    REG: RegisterSpec,
    FI: FieldSpec,
    REG::Ux: From<FI::Ux>,
    u64: From<FI::Ux>,
{
    #[doc = " Writes raw bits to the field"]
    #[inline(always)]
    pub fn set(self, value: FI::Ux) -> &'a mut REG::W {
        {
            let value = u64::from(value);
            assert!(value >= MIN && value <= MAX);
        }
        unsafe { self.bits(value) }
    }
}
impl<'a, REG, const WI: u8, FI, const MIN: u64> FieldWriter<'a, REG, WI, FI, RangeFrom<MIN>>
where
    REG: RegisterSpec,
    FI: FieldSpec,
    REG::Ux: From<FI::Ux>,
    u64: From<FI::Ux>,
{
    #[doc = " Writes raw bits to the field"]
    #[inline(always)]
    pub fn set(self, value: FI::Ux) -> &'a mut REG::W {
        {
            let value = u64::from(value);
            assert!(value >= MIN);
        }
        unsafe { self.bits(value) }
    }
}
impl<'a, REG, const WI: u8, FI, const MAX: u64> FieldWriter<'a, REG, WI, FI, RangeTo<MAX>>
where
    REG: RegisterSpec,
    FI: FieldSpec,
    REG::Ux: From<FI::Ux>,
    u64: From<FI::Ux>,
{
    #[doc = " Writes raw bits to the field"]
    #[inline(always)]
    pub fn set(self, value: FI::Ux) -> &'a mut REG::W {
        {
            let value = u64::from(value);
            assert!(value <= MAX);
        }
        unsafe { self.bits(value) }
    }
}
impl<'a, REG, const WI: u8, FI, Safety> FieldWriter<'a, REG, WI, FI, Safety>
where
    REG: RegisterSpec,
    FI: IsEnum,
    REG::Ux: From<FI::Ux>,
{
    #[doc = " Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: FI) -> &'a mut REG::W {
        unsafe { self.bits(FI::Ux::from(variant)) }
    }
}
macro_rules! bit_proxy {
    ($ writer : ident , $ mwv : ident) => {
        #[doc(hidden)]
        pub struct $mwv;
        #[doc = " Bit-wise write field proxy"]
        pub type $writer<'a, REG, FI = bool> = raw::BitWriter<'a, REG, FI, $mwv>;
        impl<'a, REG, FI> $writer<'a, REG, FI>
        where
            REG: RegisterSpec,
            bool: From<FI>,
        {
            #[doc = " Field width"]
            pub const WIDTH: u8 = 1;
            #[doc = " Field width"]
            #[inline(always)]
            pub const fn width(&self) -> u8 {
                Self::WIDTH
            }
            #[doc = " Field offset"]
            #[inline(always)]
            pub const fn offset(&self) -> u8 {
                self.o
            }
            #[doc = " Writes bit to the field"]
            #[inline(always)]
            pub fn bit(self, value: bool) -> &'a mut REG::W {
                let bits = writer_bits_mut::<REG>(self.w);
                *bits &= !(REG::Ux::ONE << self.o);
                *bits |= (REG::Ux::from(value) & REG::Ux::ONE) << self.o;
                self.w
            }
            #[doc = " Writes `variant` to the field"]
            #[inline(always)]
            pub fn variant(self, variant: FI) -> &'a mut REG::W {
                self.bit(bool::from(variant))
            }
        }
    };
}
bit_proxy!(BitWriter, BitM);
bit_proxy!(BitWriter1S, Bit1S);
bit_proxy!(BitWriter0C, Bit0C);
bit_proxy!(BitWriter1C, Bit1C);
bit_proxy!(BitWriter0S, Bit0S);
bit_proxy!(BitWriter1T, Bit1T);
bit_proxy!(BitWriter0T, Bit0T);
macro_rules! bit_op {
    ($ writer : ident , $ name : ident , $ doc : literal , set) => {
        impl<'a, REG, FI> $writer<'a, REG, FI>
        where
            REG: RegisterSpec,
            bool: From<FI>,
        {
            # [doc = $doc]
            #[inline(always)]
            pub fn $name(self) -> &'a mut REG::W {
                *writer_bits_mut::<REG>(self.w) |= REG::Ux::ONE << self.o;
                self.w
            }
        }
    };
    ($ writer : ident , $ name : ident , $ doc : literal , clear) => {
        impl<'a, REG, FI> $writer<'a, REG, FI>
        where
            REG: RegisterSpec,
            bool: From<FI>,
        {
            # [doc = $doc]
            #[inline(always)]
            pub fn $name(self) -> &'a mut REG::W {
                *writer_bits_mut::<REG>(self.w) &= !(REG::Ux::ONE << self.o);
                self.w
            }
        }
    };
}
bit_op!(BitWriter, set_bit, "Sets the field bit", set);
bit_op!(BitWriter, clear_bit, "Clears the field bit", clear);
bit_op!(BitWriter1S, set_bit, "Sets the field bit", set);
bit_op!(BitWriter0C, clear_bit, "Clears the field bit", clear);
bit_op!(
    BitWriter1C,
    clear_bit_by_one,
    "Clears the field bit by passing one",
    set
);
bit_op!(
    BitWriter0S,
    set_bit_by_zero,
    "Sets the field bit by passing zero",
    clear
);
bit_op!(
    BitWriter1T,
    toggle_bit,
    "Toggle the field bit by passing one",
    set
);
bit_op!(
    BitWriter0T,
    toggle_bit,
    "Toggle the field bit by passing zero",
    clear
);
#[doc = " A register at a fixed address."]
#[doc = ""]
#[doc = " `Reg` is a pointer. Register block accessors return it by value."]
#[repr(transparent)]
pub struct Reg<REG: RegisterSpec> {
    ptr: *mut u8,
    _marker: marker::PhantomData<REG>,
}
impl<REG: RegisterSpec> Clone for Reg<REG> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<REG: RegisterSpec> Copy for Reg<REG> {}
unsafe impl<REG: RegisterSpec> Send for Reg<REG> where REG::Ux: Send {}
impl<REG: RegisterSpec> Reg<REG> {
    #[doc = " Creates a register accessor for the given address."]
    #[doc = ""]
    #[doc = " # Safety"]
    #[doc = ""]
    #[doc = " `ptr` must point to a register of type `REG`."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self {
            ptr,
            _marker: marker::PhantomData,
        }
    }
    #[doc = " Returns the underlying memory address of register."]
    #[doc = ""]
    #[doc = " ```ignore"]
    #[doc = " let reg_ptr = periph.reg().as_ptr();"]
    #[doc = " ```"]
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut REG::Ux {
        self.ptr.cast()
    }
    #[inline(always)]
    fn aligned_ptr(&self) -> *mut REG::Ux {
        if cfg!(debug_assertions) {
            let addr = self.ptr as usize & !(core::mem::align_of::<REG::Ux>() - 1);
            addr as *mut REG::Ux
        } else {
            self.as_ptr()
        }
    }
    #[inline(always)]
    fn get(&self) -> REG::Ux {
        unsafe { self.aligned_ptr().read_volatile() }
    }
    #[inline(always)]
    fn set(&self, bits: REG::Ux) {
        unsafe { self.aligned_ptr().write_volatile(bits) }
    }
}
impl<REG: RegisterSpec> Reg<REG>
where
    REG::Access: Read,
{
    #[doc = " Reads the contents of a readable register."]
    #[doc = ""]
    #[doc = " You can read the raw contents of a register by using `bits`:"]
    #[doc = " ```ignore"]
    #[doc = " let bits = periph.reg().read().bits();"]
    #[doc = " ```"]
    #[doc = " or get the content of a particular field of a register:"]
    #[doc = " ```ignore"]
    #[doc = " let reader = periph.reg().read();"]
    #[doc = " let bits = reader.field1().bits();"]
    #[doc = " let flag = reader.field2().bit_is_set();"]
    #[doc = " ```"]
    #[inline(always)]
    pub fn read(&self) -> REG::R {
        reader::<REG>(self.get())
    }
}
impl<REG: RegisterSpec> Reg<REG>
where
    REG::Access: Write,
{
    #[doc = " Writes the reset value to a writable register."]
    #[doc = ""]
    #[doc = " Resets the register to its initial state."]
    #[inline(always)]
    pub fn reset(&self) {
        self.set(REG::RESET_VALUE)
    }
    #[doc = " Writes bits to a writable register."]
    #[doc = ""]
    #[doc = " Fields that the closure does not write keep their reset value."]
    #[inline(always)]
    pub fn write<F>(&self, f: F) -> REG::Ux
    where
        F: FnOnce(&mut REG::W) -> &mut REG::W,
    {
        let mut w = writer::<REG>(
            REG::RESET_VALUE & !REG::ONE_TO_MODIFY_FIELDS_BITMAP
                | REG::ZERO_TO_MODIFY_FIELDS_BITMAP,
        );
        f(&mut w);
        let value = writer_bits::<REG>(&w);
        self.set(value);
        value
    }
    #[doc = " Writes bits to a writable register and produces a value."]
    #[inline(always)]
    pub fn from_write<F, T>(&self, f: F) -> T
    where
        F: FnOnce(&mut REG::W) -> T,
    {
        let mut w = writer::<REG>(
            REG::RESET_VALUE & !REG::ONE_TO_MODIFY_FIELDS_BITMAP
                | REG::ZERO_TO_MODIFY_FIELDS_BITMAP,
        );
        let result = f(&mut w);
        self.set(writer_bits::<REG>(&w));
        result
    }
    #[doc = " Writes 0 to a writable register."]
    #[doc = ""]
    #[doc = " Similar to `write`, but unused bits will contain 0."]
    #[doc = ""]
    #[doc = " # Safety"]
    #[doc = ""]
    #[doc = " Unsafe to use with registers which don't allow to write 0."]
    #[inline(always)]
    pub unsafe fn write_with_zero<F>(&self, f: F) -> REG::Ux
    where
        F: FnOnce(&mut REG::W) -> &mut REG::W,
    {
        let mut w = writer::<REG>(REG::Ux::ZERO);
        f(&mut w);
        let value = writer_bits::<REG>(&w);
        self.set(value);
        value
    }
    #[doc = " Writes 0 to a writable register and produces a value."]
    #[doc = ""]
    #[doc = " Similar to `write`, but unused bits will contain 0."]
    #[doc = ""]
    #[doc = " # Safety"]
    #[doc = ""]
    #[doc = " Unsafe to use with registers which don't allow to write 0."]
    #[inline(always)]
    pub unsafe fn from_write_with_zero<F, T>(&self, f: F) -> T
    where
        F: FnOnce(&mut REG::W) -> T,
    {
        let mut w = writer::<REG>(REG::Ux::ZERO);
        let result = f(&mut w);
        self.set(writer_bits::<REG>(&w));
        result
    }
}
impl<REG: RegisterSpec> Reg<REG>
where
    REG::Access: Read + Write,
{
    #[doc = " Modifies the contents of the register by reading and then writing it."]
    #[doc = ""]
    #[doc = " Other fields will have the value they had before the call to `modify`."]
    #[inline(always)]
    pub fn modify<F>(&self, f: F) -> REG::Ux
    where
        for<'w> F: FnOnce(&REG::R, &'w mut REG::W) -> &'w mut REG::W,
    {
        let bits = self.get();
        let mut w = writer::<REG>(
            bits & !REG::ONE_TO_MODIFY_FIELDS_BITMAP | REG::ZERO_TO_MODIFY_FIELDS_BITMAP,
        );
        f(&reader::<REG>(bits), &mut w);
        let value = writer_bits::<REG>(&w);
        self.set(value);
        value
    }
    #[doc = " Modifies the contents of the register by reading and then writing it"]
    #[doc = " and produces a value."]
    #[inline(always)]
    pub fn from_modify<F, T>(&self, f: F) -> T
    where
        for<'w> F: FnOnce(&REG::R, &'w mut REG::W) -> T,
    {
        let bits = self.get();
        let mut w = writer::<REG>(
            bits & !REG::ONE_TO_MODIFY_FIELDS_BITMAP | REG::ZERO_TO_MODIFY_FIELDS_BITMAP,
        );
        let result = f(&reader::<REG>(bits), &mut w);
        self.set(writer_bits::<REG>(&w));
        result
    }
    #[doc = " Sets bits and then clears them again, with one read."]
    #[doc = ""]
    #[doc = " First writes the current value with `f(w, true)` applied, then writes that value again"]
    #[doc = " with `f(w, false)` applied. Use this to pulse reset or update bits."]
    #[doc = ""]
    #[doc = " ```ignore"]
    #[doc = " periph.reg().toggle(|w, en| w.update().bit(en));"]
    #[doc = " ```"]
    #[inline(always)]
    pub fn toggle<F>(&self, f: F)
    where
        F: Fn(&mut REG::W, bool) -> &mut REG::W,
    {
        let bits = self.modify(|_, w| f(w, true));
        self.write(|w| {
            unsafe { REG::set_bits(w, bits) };
            f(w, false)
        });
    }
}
#[doc = " A register or register block accessor, which is a pointer."]
#[doc = ""]
#[doc = " # Safety"]
#[doc = ""]
#[doc = " `from_ptr` must only store the pointer."]
pub unsafe trait FromPtr: Copy {
    #[doc = " Creates an accessor for the given address."]
    #[doc = ""]
    #[doc = " # Safety"]
    #[doc = ""]
    #[doc = " `ptr` must point to a register or register block of this type."]
    unsafe fn from_ptr(ptr: *mut u8) -> Self;
}
unsafe impl<REG: RegisterSpec> FromPtr for Reg<REG> {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self {
            ptr,
            _marker: marker::PhantomData,
        }
    }
}
#[doc = " Iterator over the elements of a register or cluster array."]
pub struct ArrayIter<T> {
    ptr: *mut u8,
    stride: usize,
    next: usize,
    len: usize,
    _item: marker::PhantomData<T>,
}
impl<T: FromPtr> ArrayIter<T> {
    #[doc = " # Safety"]
    #[doc = ""]
    #[doc = " `ptr` must point to an array of `len` elements of type `T`, `stride` bytes apart."]
    #[inline(always)]
    pub(crate) unsafe fn new(ptr: *mut u8, stride: usize, len: usize) -> Self {
        Self {
            ptr,
            stride,
            next: 0,
            len,
            _item: marker::PhantomData,
        }
    }
}
impl<T: FromPtr> Iterator for ArrayIter<T> {
    type Item = T;
    #[inline(always)]
    fn next(&mut self) -> Option<T> {
        if self.next < self.len {
            let ptr = self.ptr.wrapping_add(self.next * self.stride);
            self.next += 1;
            Some(unsafe { T::from_ptr(ptr) })
        } else {
            None
        }
    }
    #[inline(always)]
    fn nth(&mut self, n: usize) -> Option<T> {
        self.next = self.next.saturating_add(n).min(self.len);
        self.next()
    }
    #[inline(always)]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len - self.next;
        (len, Some(len))
    }
}
impl<T: FromPtr> ExactSizeIterator for ArrayIter<T> {}
#[doc = " Field reader: [`FieldReader`] or [`BitReader`]."]
pub trait FieldRead {
    #[doc = " Raw value of the field (`bool`, `u8`, `u16`, ...)."]
    type Raw;
    #[doc = " Creates a reader from the raw value of the field."]
    fn from_raw(raw: Self::Raw) -> Self;
}
impl<FI: FieldSpec> FieldRead for FieldReader<FI> {
    type Raw = FI::Ux;
    #[inline(always)]
    fn from_raw(raw: FI::Ux) -> Self {
        Self::new(raw)
    }
}
impl<FI> FieldRead for BitReader<FI> {
    type Raw = bool;
    #[inline(always)]
    fn from_raw(raw: bool) -> Self {
        Self::new(raw)
    }
}
#[doc = " Converts the bits of a field, already shifted and masked, to the raw value of the field."]
pub trait CastBits<T> {
    #[doc = " Converts the value. Bits that do not fit into `T` are dropped."]
    fn cast_bits(self) -> T;
}
macro_rules ! cast_bits { ($ ($ U : ty) ,*) => { $ (impl CastBits < bool > for $ U { # [inline (always)] fn cast_bits (self) -> bool { self != 0 } } cast_bits ! (@ to $ U : u8 , u16 , u32 , u64) ;) * } ; (@ to $ U : ty : $ ($ T : ty) ,*) => { $ (impl CastBits <$ T > for $ U { # [inline (always)] fn cast_bits (self) -> $ T { self as $ T } }) * } ; }
cast_bits!(u8, u16, u32, u64);
#[doc = " Iterator over the elements of a field array."]
pub struct FieldArrayIter<U, T> {
    bits: U,
    mask: U,
    offset: u8,
    stride: u8,
    next: u8,
    len: u8,
    _item: marker::PhantomData<T>,
}
impl<U, T> FieldArrayIter<U, T>
where
    U: RawReg + CastBits<T::Raw>,
    T: FieldRead,
{
    #[inline(always)]
    pub(crate) fn new(bits: U, offset: u8, stride: u8, mask: U, len: u8) -> Self {
        Self {
            bits,
            mask,
            offset,
            stride,
            next: 0,
            len,
            _item: marker::PhantomData,
        }
    }
}
impl<U, T> Iterator for FieldArrayIter<U, T>
where
    U: RawReg + CastBits<T::Raw>,
    T: FieldRead,
{
    type Item = T;
    #[inline(always)]
    fn next(&mut self) -> Option<T> {
        if self.next < self.len {
            let shift = self.offset + self.next * self.stride;
            self.next += 1;
            Some(T::from_raw(((self.bits >> shift) & self.mask).cast_bits()))
        } else {
            None
        }
    }
    #[inline(always)]
    fn nth(&mut self, n: usize) -> Option<T> {
        let remaining = usize::from(self.len - self.next);
        self.next = if n < remaining {
            self.next + n as u8
        } else {
            self.len
        };
        self.next()
    }
    #[inline(always)]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = usize::from(self.len - self.next);
        (len, Some(len))
    }
}
impl<U, T> ExactSizeIterator for FieldArrayIter<U, T>
where
    U: RawReg + CastBits<T::Raw>,
    T: FieldRead,
{
}
