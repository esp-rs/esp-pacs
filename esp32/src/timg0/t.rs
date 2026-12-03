#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster T%s, containing T?CONFIG, T?LO, T?HI, T?UPDATE, T?ALARMLO, T?ALARMHI, T?LOADLO, T?LOADHI, T?LOAD"]
pub struct T {
    ptr: *mut u8,
}
unsafe impl Send for T {}
unsafe impl crate::FromPtr for T {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl T {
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
    pub const fn config(self) -> CONFIG {
        unsafe { <CONFIG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn lo(self) -> LO {
        unsafe { <LO>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn hi(self) -> HI {
        unsafe { <HI>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn update(self) -> UPDATE {
        unsafe { <UPDATE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn alarmlo(self) -> ALARMLO {
        unsafe { <ALARMLO>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn alarmhi(self) -> ALARMHI {
        unsafe { <ALARMHI>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn loadlo(self) -> LOADLO {
        unsafe { <LOADLO>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn loadhi(self) -> LOADHI {
        unsafe { <LOADHI>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn load(self) -> LOAD {
        unsafe { <LOAD>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
}
#[doc = "Read-write, reset value `0x6000_2000`. Fields: [`R`](config::R), [`W`](config::W)."]
pub type CONFIG = crate::Reg<config::CONFIG_SPEC>;
#[doc = ""]
pub mod config;
#[doc = "Read-only, reset value `0`. Fields: [`R`](lo::R)."]
pub type LO = crate::Reg<lo::LO_SPEC>;
#[doc = ""]
pub mod lo;
#[doc = "Read-only, reset value `0`. Fields: [`R`](hi::R)."]
pub type HI = crate::Reg<hi::HI_SPEC>;
#[doc = ""]
pub mod hi;
#[doc = "Read-write, reset value `0`. Fields: [`R`](update::R), [`W`](update::W)."]
pub type UPDATE = crate::Reg<update::UPDATE_SPEC>;
#[doc = ""]
pub mod update;
#[doc = "Read-write, reset value `0`. Fields: [`R`](alarmlo::R), [`W`](alarmlo::W)."]
pub type ALARMLO = crate::Reg<alarmlo::ALARMLO_SPEC>;
#[doc = ""]
pub mod alarmlo;
#[doc = "Read-write, reset value `0`. Fields: [`R`](alarmhi::R), [`W`](alarmhi::W)."]
pub type ALARMHI = crate::Reg<alarmhi::ALARMHI_SPEC>;
#[doc = ""]
pub mod alarmhi;
#[doc = "Read-write, reset value `0`. Fields: [`R`](loadlo::R), [`W`](loadlo::W)."]
pub type LOADLO = crate::Reg<loadlo::LOADLO_SPEC>;
#[doc = ""]
pub mod loadlo;
#[doc = "Read-write, reset value `0`. Fields: [`R`](loadhi::R), [`W`](loadhi::W)."]
pub type LOADHI = crate::Reg<loadhi::LOADHI_SPEC>;
#[doc = ""]
pub mod loadhi;
#[doc = "Write-only, reset value `0`. Fields: [`W`](load::W)."]
pub type LOAD = crate::Reg<load::LOAD_SPEC>;
#[doc = ""]
pub mod load;
