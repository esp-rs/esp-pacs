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
    #[doc = "0x00 - PLIC MX Interrupt Enable Register"]
    #[inline(always)]
    pub const fn mxint_enable(self) -> MXINT_ENABLE {
        unsafe { <MXINT_ENABLE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - PLIC MX Interrupt Type Register"]
    #[inline(always)]
    pub const fn mxint_type(self) -> MXINT_TYPE {
        unsafe { <MXINT_TYPE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - PLIC MX Interrupt Clear Register"]
    #[inline(always)]
    pub const fn mxint_clear(self) -> MXINT_CLEAR {
        unsafe { <MXINT_CLEAR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - PLIC EMIP Status Register"]
    #[inline(always)]
    pub const fn emip_status(self) -> EMIP_STATUS {
        unsafe { <EMIP_STATUS>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10..0x90 - PLIC MX Interrupt %s Priority Register"]
    #[inline(always)]
    pub const fn mxint_pri(self, n: usize) -> MXINT_PRI {
        #[allow(clippy::no_effect)]
        [(); 32][n];
        unsafe { <MXINT_PRI>::from_ptr(self.ptr.wrapping_add(16 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10..0x90 - PLIC MX Interrupt %s Priority Register"]
    #[inline(always)]
    pub fn mxint_pri_iter(self) -> crate::ArrayIter<MXINT_PRI> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(16), 4, 32) }
    }
    #[doc = "0x90 - PLIC MX Interrupt Threshold Register"]
    #[inline(always)]
    pub const fn mxint_thresh(self) -> MXINT_THRESH {
        unsafe { <MXINT_THRESH>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - PLIC MX Interrupt Claim Register"]
    #[inline(always)]
    pub const fn mxint_claim(self) -> MXINT_CLAIM {
        unsafe { <MXINT_CLAIM>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x3fc - PLIC MX Interrupt Configuration Register (PLIC_MXINT_CONF_REG)"]
    #[inline(always)]
    pub const fn mxint_conf(self) -> MXINT_CONF {
        unsafe { <MXINT_CONF>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "PLIC MX Interrupt Enable Register\n\nRead-write, reset value `0`. Fields: [`R`](mxint_enable::R), [`W`](mxint_enable::W)."]
pub type MXINT_ENABLE = crate::Reg<mxint_enable::MXINT_ENABLE_SPEC>;
#[doc = "PLIC MX Interrupt Enable Register"]
pub mod mxint_enable;
#[doc = "PLIC MX Interrupt Type Register\n\nRead-write, reset value `0`. Fields: [`R`](mxint_type::R), [`W`](mxint_type::W)."]
pub type MXINT_TYPE = crate::Reg<mxint_type::MXINT_TYPE_SPEC>;
#[doc = "PLIC MX Interrupt Type Register"]
pub mod mxint_type;
#[doc = "PLIC MX Interrupt Clear Register\n\nRead-write, reset value `0`. Fields: [`R`](mxint_clear::R), [`W`](mxint_clear::W)."]
pub type MXINT_CLEAR = crate::Reg<mxint_clear::MXINT_CLEAR_SPEC>;
#[doc = "PLIC MX Interrupt Clear Register"]
pub mod mxint_clear;
#[doc = "PLIC EMIP Status Register\n\nRead-only, reset value `0`. Fields: [`R`](emip_status::R)."]
pub type EMIP_STATUS = crate::Reg<emip_status::EMIP_STATUS_SPEC>;
#[doc = "PLIC EMIP Status Register"]
pub mod emip_status;
#[doc = "PLIC MX Interrupt %s Priority Register\n\nRead-write, reset value `0`. Fields: [`R`](mxint_pri::R), [`W`](mxint_pri::W)."]
pub type MXINT_PRI = crate::Reg<mxint_pri::MXINT_PRI_SPEC>;
#[doc = "PLIC MX Interrupt %s Priority Register"]
pub mod mxint_pri;
#[doc = "PLIC MX Interrupt Threshold Register\n\nRead-write, reset value `0`. Fields: [`R`](mxint_thresh::R), [`W`](mxint_thresh::W)."]
pub type MXINT_THRESH = crate::Reg<mxint_thresh::MXINT_THRESH_SPEC>;
#[doc = "PLIC MX Interrupt Threshold Register"]
pub mod mxint_thresh;
#[doc = "PLIC MX Interrupt Claim Register\n\nRead-write, reset value `0`. Fields: [`R`](mxint_claim::R), [`W`](mxint_claim::W)."]
pub type MXINT_CLAIM = crate::Reg<mxint_claim::MXINT_CLAIM_SPEC>;
#[doc = "PLIC MX Interrupt Claim Register"]
pub mod mxint_claim;
#[doc = "PLIC MX Interrupt Configuration Register (PLIC_MXINT_CONF_REG)\n\nRead-write, reset value `0`. Fields: [`R`](mxint_conf::R), [`W`](mxint_conf::W)."]
pub type MXINT_CONF = crate::Reg<mxint_conf::MXINT_CONF_SPEC>;
#[doc = "PLIC MX Interrupt Configuration Register (PLIC_MXINT_CONF_REG)"]
pub mod mxint_conf;
