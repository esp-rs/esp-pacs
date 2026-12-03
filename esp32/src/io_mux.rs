#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn pin_ctrl(self) -> PIN_CTRL {
        unsafe { <PIN_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn gpio36(self) -> GPIO36 {
        unsafe { <GPIO36>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn gpio37(self) -> GPIO37 {
        unsafe { <GPIO37>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn gpio38(self) -> GPIO38 {
        unsafe { <GPIO38>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn gpio39(self) -> GPIO39 {
        unsafe { <GPIO39>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn gpio34(self) -> GPIO34 {
        unsafe { <GPIO34>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn gpio35(self) -> GPIO35 {
        unsafe { <GPIO35>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn gpio32(self) -> GPIO32 {
        unsafe { <GPIO32>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn gpio33(self) -> GPIO33 {
        unsafe { <GPIO33>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn gpio25(self) -> GPIO25 {
        unsafe { <GPIO25>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn gpio26(self) -> GPIO26 {
        unsafe { <GPIO26>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn gpio27(self) -> GPIO27 {
        unsafe { <GPIO27>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn gpio14(self) -> GPIO14 {
        unsafe { <GPIO14>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn gpio12(self) -> GPIO12 {
        unsafe { <GPIO12>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn gpio13(self) -> GPIO13 {
        unsafe { <GPIO13>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn gpio15(self) -> GPIO15 {
        unsafe { <GPIO15>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn gpio2(self) -> GPIO2 {
        unsafe { <GPIO2>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn gpio0(self) -> GPIO0 {
        unsafe { <GPIO0>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn gpio4(self) -> GPIO4 {
        unsafe { <GPIO4>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn gpio16(self) -> GPIO16 {
        unsafe { <GPIO16>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn gpio17(self) -> GPIO17 {
        unsafe { <GPIO17>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn gpio9(self) -> GPIO9 {
        unsafe { <GPIO9>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn gpio10(self) -> GPIO10 {
        unsafe { <GPIO10>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn gpio11(self) -> GPIO11 {
        unsafe { <GPIO11>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn gpio6(self) -> GPIO6 {
        unsafe { <GPIO6>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn gpio7(self) -> GPIO7 {
        unsafe { <GPIO7>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - "]
    #[inline(always)]
    pub const fn gpio8(self) -> GPIO8 {
        unsafe { <GPIO8>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - "]
    #[inline(always)]
    pub const fn gpio5(self) -> GPIO5 {
        unsafe { <GPIO5>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn gpio18(self) -> GPIO18 {
        unsafe { <GPIO18>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
    #[inline(always)]
    pub const fn gpio19(self) -> GPIO19 {
        unsafe { <GPIO19>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - "]
    #[inline(always)]
    pub const fn gpio20(self) -> GPIO20 {
        unsafe { <GPIO20>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - "]
    #[inline(always)]
    pub const fn gpio21(self) -> GPIO21 {
        unsafe { <GPIO21>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn gpio22(self) -> GPIO22 {
        unsafe { <GPIO22>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn gpio3(self) -> GPIO3 {
        unsafe { <GPIO3>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - "]
    #[inline(always)]
    pub const fn gpio1(self) -> GPIO1 {
        unsafe { <GPIO1>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn gpio23(self) -> GPIO23 {
        unsafe { <GPIO23>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - "]
    #[inline(always)]
    pub const fn gpio24(self) -> GPIO24 {
        unsafe { <GPIO24>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](pin_ctrl::R), [`W`](pin_ctrl::W)."]
pub type PIN_CTRL = crate::Reg<pin_ctrl::PIN_CTRL_SPEC>;
#[doc = ""]
pub mod pin_ctrl;
pub use gpio0 as gpio36;
pub use gpio0 as gpio37;
pub use gpio0 as gpio38;
pub use gpio0 as gpio39;
pub use gpio0 as gpio34;
pub use gpio0 as gpio35;
pub use gpio0 as gpio32;
pub use gpio0 as gpio33;
pub use gpio0 as gpio25;
pub use gpio0 as gpio26;
pub use gpio0 as gpio27;
pub use gpio0 as gpio14;
pub use gpio0 as gpio12;
pub use gpio0 as gpio13;
pub use gpio0 as gpio15;
pub use gpio0 as gpio2;
pub use GPIO0 as GPIO36;
pub use GPIO0 as GPIO37;
pub use GPIO0 as GPIO38;
pub use GPIO0 as GPIO39;
pub use GPIO0 as GPIO34;
pub use GPIO0 as GPIO35;
pub use GPIO0 as GPIO32;
pub use GPIO0 as GPIO33;
pub use GPIO0 as GPIO25;
pub use GPIO0 as GPIO26;
pub use GPIO0 as GPIO27;
pub use GPIO0 as GPIO14;
pub use GPIO0 as GPIO12;
pub use GPIO0 as GPIO13;
pub use GPIO0 as GPIO15;
pub use GPIO0 as GPIO2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](gpio0::R), [`W`](gpio0::W)."]
pub type GPIO0 = crate::Reg<gpio0::GPIO0_SPEC>;
#[doc = ""]
pub mod gpio0;
pub use gpio0 as gpio4;
pub use gpio0 as gpio16;
pub use gpio0 as gpio17;
pub use gpio0 as gpio9;
pub use gpio0 as gpio10;
pub use gpio0 as gpio11;
pub use gpio0 as gpio6;
pub use gpio0 as gpio7;
pub use gpio0 as gpio8;
pub use gpio0 as gpio5;
pub use gpio0 as gpio18;
pub use gpio0 as gpio19;
pub use gpio0 as gpio20;
pub use gpio0 as gpio21;
pub use gpio0 as gpio22;
pub use gpio0 as gpio3;
pub use gpio0 as gpio1;
pub use gpio0 as gpio23;
pub use gpio0 as gpio24;
pub use GPIO0 as GPIO4;
pub use GPIO0 as GPIO16;
pub use GPIO0 as GPIO17;
pub use GPIO0 as GPIO9;
pub use GPIO0 as GPIO10;
pub use GPIO0 as GPIO11;
pub use GPIO0 as GPIO6;
pub use GPIO0 as GPIO7;
pub use GPIO0 as GPIO8;
pub use GPIO0 as GPIO5;
pub use GPIO0 as GPIO18;
pub use GPIO0 as GPIO19;
pub use GPIO0 as GPIO20;
pub use GPIO0 as GPIO21;
pub use GPIO0 as GPIO22;
pub use GPIO0 as GPIO3;
pub use GPIO0 as GPIO1;
pub use GPIO0 as GPIO23;
pub use GPIO0 as GPIO24;
