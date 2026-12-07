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
    #[doc = "0x00 - PLIC UX Interrupt Enable Register"]
    #[inline(always)]
    pub const fn uxint_enable(self) -> UXINT_ENABLE {
        unsafe { <UXINT_ENABLE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - PLIC UX Interrupt Type Register"]
    #[inline(always)]
    pub const fn uxint_type(self) -> UXINT_TYPE {
        unsafe { <UXINT_TYPE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - PLIC UX Interrupt Clear Register"]
    #[inline(always)]
    pub const fn uxint_clear(self) -> UXINT_CLEAR {
        unsafe { <UXINT_CLEAR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - PLIC EMIP Status Register"]
    #[inline(always)]
    pub const fn euip_status(self) -> EUIP_STATUS {
        unsafe { <EUIP_STATUS>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10..0x90 - PLIC UX Interrupt %s Priority Register"]
    #[inline(always)]
    pub const fn uxint_pri(self, n: usize) -> UXINT_PRI {
        #[allow(clippy::no_effect)]
        [(); 32][n];
        unsafe { <UXINT_PRI>::from_ptr(self.ptr.wrapping_add(16 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10..0x90 - PLIC UX Interrupt %s Priority Register"]
    #[inline(always)]
    pub fn uxint_pri_iter(self) -> crate::ArrayIter<UXINT_PRI> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(16), 4, 32) }
    }
    #[doc = "0x90 - PLIC UX Interrupt Threshold Register"]
    #[inline(always)]
    pub const fn uxint_thresh(self) -> UXINT_THRESH {
        unsafe { <UXINT_THRESH>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - PLIC UX Interrupt Claim Register"]
    #[inline(always)]
    pub const fn uxint_claim(self) -> UXINT_CLAIM {
        unsafe { <UXINT_CLAIM>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x3fc - PLIC UX Interrupt Configuration Register (PLIC_UXINT_CONF_REG)"]
    #[inline(always)]
    pub const fn uxint_conf(self) -> UXINT_CONF {
        unsafe { <UXINT_CONF>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "PLIC UX Interrupt Enable Register\n\nRead-write, reset value `0`. Fields: [`R`](uxint_enable::R), [`W`](uxint_enable::W)."]
pub type UXINT_ENABLE = crate::Reg<uxint_enable::UXINT_ENABLE_SPEC>;
#[doc = "PLIC UX Interrupt Enable Register"]
pub mod uxint_enable;
#[doc = "PLIC UX Interrupt Type Register\n\nRead-write, reset value `0`. Fields: [`R`](uxint_type::R), [`W`](uxint_type::W)."]
pub type UXINT_TYPE = crate::Reg<uxint_type::UXINT_TYPE_SPEC>;
#[doc = "PLIC UX Interrupt Type Register"]
pub mod uxint_type;
#[doc = "PLIC UX Interrupt Clear Register\n\nRead-write, reset value `0`. Fields: [`R`](uxint_clear::R), [`W`](uxint_clear::W)."]
pub type UXINT_CLEAR = crate::Reg<uxint_clear::UXINT_CLEAR_SPEC>;
#[doc = "PLIC UX Interrupt Clear Register"]
pub mod uxint_clear;
#[doc = "PLIC EMIP Status Register\n\nRead-only, reset value `0`. Fields: [`R`](euip_status::R)."]
pub type EUIP_STATUS = crate::Reg<euip_status::EUIP_STATUS_SPEC>;
#[doc = "PLIC EMIP Status Register"]
pub mod euip_status;
#[doc = "PLIC UX Interrupt %s Priority Register\n\nRead-write, reset value `0`. Fields: [`R`](uxint_pri::R), [`W`](uxint_pri::W)."]
pub type UXINT_PRI = crate::Reg<uxint_pri::UXINT_PRI_SPEC>;
#[doc = "PLIC UX Interrupt %s Priority Register"]
pub mod uxint_pri;
#[doc = "PLIC UX Interrupt Threshold Register\n\nRead-write, reset value `0`. Fields: [`R`](uxint_thresh::R), [`W`](uxint_thresh::W)."]
pub type UXINT_THRESH = crate::Reg<uxint_thresh::UXINT_THRESH_SPEC>;
#[doc = "PLIC UX Interrupt Threshold Register"]
pub mod uxint_thresh;
#[doc = "PLIC UX Interrupt Claim Register\n\nRead-write, reset value `0`. Fields: [`R`](uxint_claim::R), [`W`](uxint_claim::W)."]
pub type UXINT_CLAIM = crate::Reg<uxint_claim::UXINT_CLAIM_SPEC>;
#[doc = "PLIC UX Interrupt Claim Register"]
pub mod uxint_claim;
#[doc = "PLIC UX Interrupt Configuration Register (PLIC_UXINT_CONF_REG)\n\nRead-write, reset value `0`. Fields: [`R`](uxint_conf::R), [`W`](uxint_conf::W)."]
pub type UXINT_CONF = crate::Reg<uxint_conf::UXINT_CONF_SPEC>;
#[doc = "PLIC UX Interrupt Configuration Register (PLIC_UXINT_CONF_REG)"]
pub mod uxint_conf;
