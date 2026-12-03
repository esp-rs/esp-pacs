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
    #[doc = "0x00 - QoS block version ID (typo matches IDF symbol)"]
    #[inline(always)]
    pub const fn verid_fileds(self) -> VERID_FILEDS {
        unsafe { <VERID_FILEDS>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - QoS hardware configuration"]
    #[inline(always)]
    pub const fn hw_cfg(self) -> HW_CFG {
        unsafe { <HW_CFG>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - QoS indirect command"]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - QoS indirect data"]
    #[inline(always)]
    pub const fn data(self) -> DATA {
        unsafe { <DATA>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
}
#[doc = "QoS block version ID (typo matches IDF symbol)\n\nRead-only, reset value `0`. Fields: [`R`](verid_fileds::R)."]
pub type VERID_FILEDS = crate::Reg<verid_fileds::VERID_FILEDS_SPEC>;
#[doc = "QoS block version ID (typo matches IDF symbol)"]
pub mod verid_fileds;
#[doc = "QoS hardware configuration\n\nRead-only, reset value `0`. Fields: [`R`](hw_cfg::R)."]
pub type HW_CFG = crate::Reg<hw_cfg::HW_CFG_SPEC>;
#[doc = "QoS hardware configuration"]
pub mod hw_cfg;
#[doc = "QoS indirect command\n\nRead-write, reset value `0`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "QoS indirect command"]
pub mod cmd;
#[doc = "QoS indirect data\n\nRead-write, reset value `0`. Fields: [`R`](data::R), [`W`](data::W)."]
pub type DATA = crate::Reg<data::DATA_SPEC>;
#[doc = "QoS indirect data"]
pub mod data;
