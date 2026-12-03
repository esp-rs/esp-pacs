#[doc = "Register `PM_TOP_STS` reader"]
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
    #[doc = "Bit 0 - cali done signal from PM TOP"]
    #[inline(always)]
    pub fn pm_top_cal_done(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - vcm_ready signal from PM TOP"]
    #[inline(always)]
    pub fn pm_top_dcdc_vcm_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "`PM_TOP_STS` register"]
pub struct PM_TOP_STS_SPEC;
unsafe impl crate::RegisterSpec for PM_TOP_STS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
