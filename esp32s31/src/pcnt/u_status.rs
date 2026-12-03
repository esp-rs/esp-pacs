#[doc = "Register `U%s_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Represents the pulse counter status of PCNT_U%s corresponding to 0. \\\\ 0: pulse counter decreases from positive to 0\\\\ 1: pulse counter increases from negative to 0\\\\ 2: pulse counter is negative\\\\ 3: pulse counter is positive \\\\"]
    #[inline(always)]
    pub fn zero_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Represents the latched value of thres1 event of PCNT_U%s when threshold event interrupt is valid. \\\\ 0: others\\\\ 1: the current pulse counter equals to thres1 and thres1 event is valid \\\\"]
    #[inline(always)]
    pub fn thres1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents the latched value of thres0 event of PCNT_U%s when threshold event interrupt is valid. \\\\ 0: others\\\\ 1: the current pulse counter equals to thres0 and thres0 event is valid \\\\"]
    #[inline(always)]
    pub fn thres0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents the latched value of low limit event of PCNT_U%s when threshold event interrupt is valid. \\\\ 0: others\\\\ 1: the current pulse counter equals to thr_l_lim and low limit event is valid. \\\\"]
    #[inline(always)]
    pub fn l_lim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents the latched value of high limit event of PCNT_U%s when threshold event interrupt is valid. \\\\ 0: others\\\\ 1: the current pulse counter equals to thr_h_lim and high limit event is valid. \\\\"]
    #[inline(always)]
    pub fn h_lim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents the latched value of zero threshold event of PCNT_U%s when threshold event interrupt is valid. \\\\ 0: others\\\\ 1: the current pulse counter equals to 0 and zero threshold event is valid. \\\\"]
    #[inline(always)]
    pub fn zero(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents the latched value of step counter event of PCNT_U%s when step counter event interrupt is valid. 1: the current pulse counter decrement equals to reg_cnt_step and step counter event is valid. 0: others"]
    #[inline(always)]
    pub fn h_step(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents the latched value of step counter event of PCNT_U%s when step counter event interrupt is valid. 1: the current pulse counter increment equals to reg_cnt_step and step counter event is valid. 0: others"]
    #[inline(always)]
    pub fn l_step(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
#[doc = "`U%s_STATUS` register"]
pub struct U_STATUS_SPEC;
unsafe impl crate::RegisterSpec for U_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
