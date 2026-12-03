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
    #[doc = "0x04 - NA"]
    #[inline(always)]
    pub const fn config(self) -> CONFIG {
        unsafe { <CONFIG>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - NA"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - NA"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - INSET allows setting enables for interrupts(connecting the corresponding STATUS source to causing an IRQ to the processor)"]
    #[inline(always)]
    pub const fn intset(self) -> INTSET {
        unsafe { <INTSET>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - NA"]
    #[inline(always)]
    pub const fn intclr(self) -> INTCLR {
        unsafe { <INTCLR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - NA"]
    #[inline(always)]
    pub const fn intmasked(self) -> INTMASKED {
        unsafe { <INTMASKED>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x2c - NA"]
    #[inline(always)]
    pub const fn datactrl(self) -> DATACTRL {
        unsafe { <DATACTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - NA"]
    #[inline(always)]
    pub const fn wdatab(self) -> WDATAB {
        unsafe { <WDATAB>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - NA"]
    #[inline(always)]
    pub const fn wdatabe(self) -> WDATABE {
        unsafe { <WDATABE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x40 - Read Byte Data (from-bus) register"]
    #[inline(always)]
    pub const fn rdarab(self) -> RDARAB {
        unsafe { <RDARAB>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x48 - Read Half-word Data (from-bus) register"]
    #[inline(always)]
    pub const fn rdatah(self) -> RDATAH {
        unsafe { <RDATAH>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x5c - NA"]
    #[inline(always)]
    pub const fn capabilities2(self) -> CAPABILITIES2 {
        unsafe { <CAPABILITIES2>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - NA"]
    #[inline(always)]
    pub const fn capabilities(self) -> CAPABILITIES {
        unsafe { <CAPABILITIES>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x6c - NA"]
    #[inline(always)]
    pub const fn idpartno(self) -> IDPARTNO {
        unsafe { <IDPARTNO>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - NA"]
    #[inline(always)]
    pub const fn idext(self) -> IDEXT {
        unsafe { <IDEXT>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - NA"]
    #[inline(always)]
    pub const fn vendorid(self) -> VENDORID {
        unsafe { <VENDORID>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
}
#[doc = "NA\n\nRead-write, reset value `0x002f_0001`. Fields: [`R`](config::R), [`W`](config::W)."]
pub type CONFIG = crate::Reg<config::CONFIG_SPEC>;
#[doc = "NA"]
pub mod config;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](status::R), [`W`](status::W)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "NA"]
pub mod status;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "NA"]
pub mod ctrl;
#[doc = "INSET allows setting enables for interrupts(connecting the corresponding STATUS source to causing an IRQ to the processor)\n\nRead-write, reset value `0`. Fields: [`R`](intset::R), [`W`](intset::W)."]
pub type INTSET = crate::Reg<intset::INTSET_SPEC>;
#[doc = "INSET allows setting enables for interrupts(connecting the corresponding STATUS source to causing an IRQ to the processor)"]
pub mod intset;
#[doc = "NA\n\nWrite-only, reset value `0`. Fields: [`W`](intclr::W)."]
pub type INTCLR = crate::Reg<intclr::INTCLR_SPEC>;
#[doc = "NA"]
pub mod intclr;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](intmasked::R)."]
pub type INTMASKED = crate::Reg<intmasked::INTMASKED_SPEC>;
#[doc = "NA"]
pub mod intmasked;
#[doc = "NA\n\nRead-write, reset value `0xb0`. Fields: [`R`](datactrl::R), [`W`](datactrl::W)."]
pub type DATACTRL = crate::Reg<datactrl::DATACTRL_SPEC>;
#[doc = "NA"]
pub mod datactrl;
#[doc = "NA\n\nWrite-only, reset value `0`. Fields: [`W`](wdatab::W)."]
pub type WDATAB = crate::Reg<wdatab::WDATAB_SPEC>;
#[doc = "NA"]
pub mod wdatab;
#[doc = "NA\n\nWrite-only, reset value `0`. Fields: [`W`](wdatabe::W)."]
pub type WDATABE = crate::Reg<wdatabe::WDATABE_SPEC>;
#[doc = "NA"]
pub mod wdatabe;
#[doc = "Read Byte Data (from-bus) register\n\nRead-only, reset value `0`. Fields: [`R`](rdarab::R)."]
pub type RDARAB = crate::Reg<rdarab::RDARAB_SPEC>;
#[doc = "Read Byte Data (from-bus) register"]
pub mod rdarab;
#[doc = "Read Half-word Data (from-bus) register\n\nRead-only, reset value `0`. Fields: [`R`](rdatah::R)."]
pub type RDATAH = crate::Reg<rdatah::RDATAH_SPEC>;
#[doc = "Read Half-word Data (from-bus) register"]
pub mod rdatah;
#[doc = "NA\n\nRead-only, reset value `0x0100`. Fields: [`R`](capabilities2::R)."]
pub type CAPABILITIES2 = crate::Reg<capabilities2::CAPABILITIES2_SPEC>;
#[doc = "NA"]
pub mod capabilities2;
#[doc = "NA\n\nRead-only, reset value `0x7c13_fc1c`. Fields: [`R`](capabilities::R)."]
pub type CAPABILITIES = crate::Reg<capabilities::CAPABILITIES_SPEC>;
#[doc = "NA"]
pub mod capabilities;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](idpartno::R), [`W`](idpartno::W)."]
pub type IDPARTNO = crate::Reg<idpartno::IDPARTNO_SPEC>;
#[doc = "NA"]
pub mod idpartno;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](idext::R), [`W`](idext::W)."]
pub type IDEXT = crate::Reg<idext::IDEXT_SPEC>;
#[doc = "NA"]
pub mod idext;
#[doc = "NA\n\nRead-write, reset value `0x5550`. Fields: [`R`](vendorid::R), [`W`](vendorid::W)."]
pub type VENDORID = crate::Reg<vendorid::VENDORID_SPEC>;
#[doc = "NA"]
pub mod vendorid;
