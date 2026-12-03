#[doc = "Register `TCM_SW_PARITY_BWE_MASK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TCM_SW_PARITY_BWE_MASK` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set 1 to mask tcm bwe parity code bit"]
    #[inline(always)]
    pub fn reg_tcm_sw_parity_bwe_mask_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set 1 to mask tcm bwe parity code bit"]
    #[inline(always)]
    pub fn reg_tcm_sw_parity_bwe_mask_ctrl(
        &mut self,
    ) -> crate::BitWriter<'_, TCM_SW_PARITY_BWE_MASK_SPEC> {
        <crate::BitWriter<'_, TCM_SW_PARITY_BWE_MASK_SPEC>>::new(self, 0)
    }
}
#[doc = "`TCM_SW_PARITY_BWE_MASK` register"]
pub struct TCM_SW_PARITY_BWE_MASK_SPEC;
unsafe impl crate::RegisterSpec for TCM_SW_PARITY_BWE_MASK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
