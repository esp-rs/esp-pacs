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
    #[doc = "0x00..0x40 - "]
    #[inline(always)]
    pub const fn massege(self, n: usize) -> MASSEGE {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <MASSEGE>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x40 - "]
    #[inline(always)]
    pub fn massege_iter(self) -> crate::ArrayIter<MASSEGE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 16) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn lp_int_raw(self) -> LP_INT_RAW {
        unsafe { <LP_INT_RAW>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn lp_int_st(self) -> LP_INT_ST {
        unsafe { <LP_INT_ST>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn lp_int_ena(self) -> LP_INT_ENA {
        unsafe { <LP_INT_ENA>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn lp_int_clr(self) -> LP_INT_CLR {
        unsafe { <LP_INT_CLR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn hp_int_raw(self) -> HP_INT_RAW {
        unsafe { <HP_INT_RAW>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn hp_int_st(self) -> HP_INT_ST {
        unsafe { <HP_INT_ST>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn hp_int_ena(self) -> HP_INT_ENA {
        unsafe { <HP_INT_ENA>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn hp_int_clr(self) -> HP_INT_CLR {
        unsafe { <HP_INT_CLR>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn reg_clk_en(self) -> REG_CLK_EN {
        unsafe { <REG_CLK_EN>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](massege::R), [`W`](massege::W)."]
pub type MASSEGE = crate::Reg<massege::MASSEGE_SPEC>;
#[doc = ""]
pub mod massege;
#[doc = "Read-only, reset value `0`. Fields: [`R`](lp_int_raw::R)."]
pub type LP_INT_RAW = crate::Reg<lp_int_raw::LP_INT_RAW_SPEC>;
#[doc = ""]
pub mod lp_int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](lp_int_st::R)."]
pub type LP_INT_ST = crate::Reg<lp_int_st::LP_INT_ST_SPEC>;
#[doc = ""]
pub mod lp_int_st;
#[doc = "Read-write, reset value `0xff`. Fields: [`R`](lp_int_ena::R), [`W`](lp_int_ena::W)."]
pub type LP_INT_ENA = crate::Reg<lp_int_ena::LP_INT_ENA_SPEC>;
#[doc = ""]
pub mod lp_int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](lp_int_clr::W)."]
pub type LP_INT_CLR = crate::Reg<lp_int_clr::LP_INT_CLR_SPEC>;
#[doc = ""]
pub mod lp_int_clr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](hp_int_raw::R)."]
pub type HP_INT_RAW = crate::Reg<hp_int_raw::HP_INT_RAW_SPEC>;
#[doc = ""]
pub mod hp_int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](hp_int_st::R)."]
pub type HP_INT_ST = crate::Reg<hp_int_st::HP_INT_ST_SPEC>;
#[doc = ""]
pub mod hp_int_st;
#[doc = "Read-write, reset value `0xff`. Fields: [`R`](hp_int_ena::R), [`W`](hp_int_ena::W)."]
pub type HP_INT_ENA = crate::Reg<hp_int_ena::HP_INT_ENA_SPEC>;
#[doc = ""]
pub mod hp_int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](hp_int_clr::W)."]
pub type HP_INT_CLR = crate::Reg<hp_int_clr::HP_INT_CLR_SPEC>;
#[doc = ""]
pub mod hp_int_clr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](reg_clk_en::R), [`W`](reg_clk_en::W)."]
pub type REG_CLK_EN = crate::Reg<reg_clk_en::REG_CLK_EN_SPEC>;
#[doc = ""]
pub mod reg_clk_en;
