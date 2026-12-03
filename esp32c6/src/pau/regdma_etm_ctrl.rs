#[doc = "Register `REGDMA_ETM_CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - etm_start_0 reg"]
    #[inline(always)]
    pub fn etm_start_0(&mut self) -> crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC> {
        <crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - etm_start_1 reg"]
    #[inline(always)]
    pub fn etm_start_1(&mut self) -> crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC> {
        <crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - etm_start_2 reg"]
    #[inline(always)]
    pub fn etm_start_2(&mut self) -> crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC> {
        <crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - etm_start_3 reg"]
    #[inline(always)]
    pub fn etm_start_3(&mut self) -> crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC> {
        <crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC>>::new(self, 3)
    }
}
#[doc = "`REGDMA_ETM_CTRL` register"]
pub struct REGDMA_ETM_CTRL_SPEC;
unsafe impl crate::RegisterSpec for REGDMA_ETM_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
