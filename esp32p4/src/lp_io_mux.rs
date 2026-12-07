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
    #[doc = "0x00 - Reserved"]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Reserved"]
    #[inline(always)]
    pub const fn ver_date(self) -> VER_DATE {
        unsafe { <VER_DATE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08..0x48 - LP IO MUX configuration register for pad %s"]
    #[inline(always)]
    pub const fn pad(self, n: usize) -> PAD {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <PAD>::from_ptr(self.ptr.wrapping_add(8 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x48 - LP IO MUX configuration register for pad %s"]
    #[inline(always)]
    pub fn pad_iter(self) -> crate::ArrayIter<PAD> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8), 4, 16) }
    }
    #[doc = "0x48 - Reserved"]
    #[inline(always)]
    pub const fn ext_wakeup0_sel(self) -> EXT_WAKEUP0_SEL {
        unsafe { <EXT_WAKEUP0_SEL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Reserved"]
    #[inline(always)]
    pub const fn lp_pad_hold(self) -> LP_PAD_HOLD {
        unsafe { <LP_PAD_HOLD>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Reserved"]
    #[inline(always)]
    pub const fn lp_pad_hys(self) -> LP_PAD_HYS {
        unsafe { <LP_PAD_HYS>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
}
#[doc = "Reserved\n\nRead-write, reset value `0x01`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "Reserved"]
pub mod clk_en;
#[doc = "Reserved\n\nRead-write, reset value `0x0023_0313`. Fields: [`R`](ver_date::R), [`W`](ver_date::W)."]
pub type VER_DATE = crate::Reg<ver_date::VER_DATE_SPEC>;
#[doc = "Reserved"]
pub mod ver_date;
#[doc = "LP IO MUX configuration register for pad %s\n\nRead-write, reset value `0`. Fields: [`R`](pad::R), [`W`](pad::W)."]
pub type PAD = crate::Reg<pad::PAD_SPEC>;
#[doc = "LP IO MUX configuration register for pad %s"]
pub mod pad;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup0_sel::R), [`W`](ext_wakeup0_sel::W)."]
pub type EXT_WAKEUP0_SEL = crate::Reg<ext_wakeup0_sel::EXT_WAKEUP0_SEL_SPEC>;
#[doc = "Reserved"]
pub mod ext_wakeup0_sel;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](lp_pad_hold::R), [`W`](lp_pad_hold::W)."]
pub type LP_PAD_HOLD = crate::Reg<lp_pad_hold::LP_PAD_HOLD_SPEC>;
#[doc = "Reserved"]
pub mod lp_pad_hold;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](lp_pad_hys::R), [`W`](lp_pad_hys::W)."]
pub type LP_PAD_HYS = crate::Reg<lp_pad_hys::LP_PAD_HYS_SPEC>;
#[doc = "Reserved"]
pub mod lp_pad_hys;
