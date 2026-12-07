#[doc = "Register `REGDMA_ETM_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGDMA_ETM_CTRL` writer"]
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
    #[doc = "Bits 4:8 - etm_link sel"]
    #[inline(always)]
    pub fn etm_link_sel_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x1f) as u8)
    }
    #[doc = "Bits 9:13 - etm_link sel"]
    #[inline(always)]
    pub fn etm_link_sel_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x1f) as u8)
    }
    #[doc = "Bits 14:18 - etm_link sel"]
    #[inline(always)]
    pub fn etm_link_sel_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x1f) as u8)
    }
    #[doc = "Bits 19:23 - etm_link sel"]
    #[inline(always)]
    pub fn etm_link_sel_3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x1f) as u8)
    }
    #[doc = "Bit 24 - etm_retry"]
    #[inline(always)]
    pub fn etm_retry_en_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - etm_retry"]
    #[inline(always)]
    pub fn etm_retry_en_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - etm_retry"]
    #[inline(always)]
    pub fn etm_retry_en_2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - etm_retry"]
    #[inline(always)]
    pub fn etm_retry_en_3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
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
    #[doc = "Bits 4:8 - etm_link sel"]
    #[inline(always)]
    pub fn etm_link_sel_0(&mut self) -> crate::FieldWriter<'_, REGDMA_ETM_CTRL_SPEC, 5> {
        <crate::FieldWriter<'_, REGDMA_ETM_CTRL_SPEC, 5>>::new(self, 4)
    }
    #[doc = "Bits 9:13 - etm_link sel"]
    #[inline(always)]
    pub fn etm_link_sel_1(&mut self) -> crate::FieldWriter<'_, REGDMA_ETM_CTRL_SPEC, 5> {
        <crate::FieldWriter<'_, REGDMA_ETM_CTRL_SPEC, 5>>::new(self, 9)
    }
    #[doc = "Bits 14:18 - etm_link sel"]
    #[inline(always)]
    pub fn etm_link_sel_2(&mut self) -> crate::FieldWriter<'_, REGDMA_ETM_CTRL_SPEC, 5> {
        <crate::FieldWriter<'_, REGDMA_ETM_CTRL_SPEC, 5>>::new(self, 14)
    }
    #[doc = "Bits 19:23 - etm_link sel"]
    #[inline(always)]
    pub fn etm_link_sel_3(&mut self) -> crate::FieldWriter<'_, REGDMA_ETM_CTRL_SPEC, 5> {
        <crate::FieldWriter<'_, REGDMA_ETM_CTRL_SPEC, 5>>::new(self, 19)
    }
    #[doc = "Bit 24 - etm_retry"]
    #[inline(always)]
    pub fn etm_retry_en_0(&mut self) -> crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC> {
        <crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - etm_retry"]
    #[inline(always)]
    pub fn etm_retry_en_1(&mut self) -> crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC> {
        <crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - etm_retry"]
    #[inline(always)]
    pub fn etm_retry_en_2(&mut self) -> crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC> {
        <crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - etm_retry"]
    #[inline(always)]
    pub fn etm_retry_en_3(&mut self) -> crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC> {
        <crate::BitWriter<'_, REGDMA_ETM_CTRL_SPEC>>::new(self, 27)
    }
}
#[doc = "`REGDMA_ETM_CTRL` register"]
pub struct REGDMA_ETM_CTRL_SPEC;
unsafe impl crate::RegisterSpec for REGDMA_ETM_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
