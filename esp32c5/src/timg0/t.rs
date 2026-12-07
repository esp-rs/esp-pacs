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
    #[doc = "0x00 - Timer 0 configuration register"]
    #[inline(always)]
    pub const fn config(self) -> CONFIG {
        unsafe { <CONFIG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Timer 0 current value, low 32 bits"]
    #[inline(always)]
    pub const fn lo(self) -> LO {
        unsafe { <LO>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Timer 0 current value, high 22 bits"]
    #[inline(always)]
    pub const fn hi(self) -> HI {
        unsafe { <HI>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Write to copy current timer value to TIMGn_T0LO_REG or TIMGn_T0HI_REG"]
    #[inline(always)]
    pub const fn update(self) -> UPDATE {
        unsafe { <UPDATE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Timer 0 alarm value, low 32 bits"]
    #[inline(always)]
    pub const fn alarmlo(self) -> ALARMLO {
        unsafe { <ALARMLO>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Timer 0 alarm value, high bits"]
    #[inline(always)]
    pub const fn alarmhi(self) -> ALARMHI {
        unsafe { <ALARMHI>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Timer 0 reload value, low 32 bits"]
    #[inline(always)]
    pub const fn loadlo(self) -> LOADLO {
        unsafe { <LOADLO>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Timer 0 reload value, high 22 bits"]
    #[inline(always)]
    pub const fn loadhi(self) -> LOADHI {
        unsafe { <LOADHI>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Write to reload timer from TIMG_T0LOADLO_REG or TIMG_T0LOADHI_REG"]
    #[inline(always)]
    pub const fn load(self) -> LOAD {
        unsafe { <LOAD>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
}
#[doc = "Timer 0 configuration register\n\nRead-write, reset value `0x6000_2000`. Fields: [`R`](config::R), [`W`](config::W)."]
pub type CONFIG = crate::Reg<config::CONFIG_SPEC>;
#[doc = "Timer 0 configuration register"]
pub mod config;
#[doc = "Timer 0 current value, low 32 bits\n\nRead-only, reset value `0`. Fields: [`R`](lo::R)."]
pub type LO = crate::Reg<lo::LO_SPEC>;
#[doc = "Timer 0 current value, low 32 bits"]
pub mod lo;
#[doc = "Timer 0 current value, high 22 bits\n\nRead-only, reset value `0`. Fields: [`R`](hi::R)."]
pub type HI = crate::Reg<hi::HI_SPEC>;
#[doc = "Timer 0 current value, high 22 bits"]
pub mod hi;
#[doc = "Write to copy current timer value to TIMGn_T0LO_REG or TIMGn_T0HI_REG\n\nRead-write, reset value `0`. Fields: [`R`](update::R), [`W`](update::W)."]
pub type UPDATE = crate::Reg<update::UPDATE_SPEC>;
#[doc = "Write to copy current timer value to TIMGn_T0LO_REG or TIMGn_T0HI_REG"]
pub mod update;
#[doc = "Timer 0 alarm value, low 32 bits\n\nRead-write, reset value `0`. Fields: [`R`](alarmlo::R), [`W`](alarmlo::W)."]
pub type ALARMLO = crate::Reg<alarmlo::ALARMLO_SPEC>;
#[doc = "Timer 0 alarm value, low 32 bits"]
pub mod alarmlo;
#[doc = "Timer 0 alarm value, high bits\n\nRead-write, reset value `0`. Fields: [`R`](alarmhi::R), [`W`](alarmhi::W)."]
pub type ALARMHI = crate::Reg<alarmhi::ALARMHI_SPEC>;
#[doc = "Timer 0 alarm value, high bits"]
pub mod alarmhi;
#[doc = "Timer 0 reload value, low 32 bits\n\nRead-write, reset value `0`. Fields: [`R`](loadlo::R), [`W`](loadlo::W)."]
pub type LOADLO = crate::Reg<loadlo::LOADLO_SPEC>;
#[doc = "Timer 0 reload value, low 32 bits"]
pub mod loadlo;
#[doc = "Timer 0 reload value, high 22 bits\n\nRead-write, reset value `0`. Fields: [`R`](loadhi::R), [`W`](loadhi::W)."]
pub type LOADHI = crate::Reg<loadhi::LOADHI_SPEC>;
#[doc = "Timer 0 reload value, high 22 bits"]
pub mod loadhi;
#[doc = "Write to reload timer from TIMG_T0LOADLO_REG or TIMG_T0LOADHI_REG\n\nWrite-only, reset value `0`. Fields: [`W`](load::W)."]
pub type LOAD = crate::Reg<load::LOAD_SPEC>;
#[doc = "Write to reload timer from TIMG_T0LOADLO_REG or TIMG_T0LOADHI_REG"]
pub mod load;
