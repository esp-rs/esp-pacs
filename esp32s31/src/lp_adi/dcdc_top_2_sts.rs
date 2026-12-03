#[doc = "Register `DCDC_TOP_2_STS` reader"]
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
    #[doc = "Bit 0 - cali done signal from dcdc 2 top"]
    #[inline(always)]
    pub fn dcdc_top_2_cal_done(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - in vcm signal from dcdc 2 top"]
    #[inline(always)]
    pub fn dcdc_top_2_in_vcm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - in ccm signal from dcdc 2 top"]
    #[inline(always)]
    pub fn dcdc_top_2_in_ccm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - vcm_ready signal from dcdc 2 top"]
    #[inline(always)]
    pub fn dcdc_top_2_vcm_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
#[doc = "`DCDC_TOP_2_STS` register"]
pub struct DCDC_TOP_2_STS_SPEC;
unsafe impl crate::RegisterSpec for DCDC_TOP_2_STS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
