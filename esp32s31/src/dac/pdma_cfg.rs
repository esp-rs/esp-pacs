#[doc = "Register `PDMA_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PDMA_CFG` writer"]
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
    #[doc = "Bit 0 - 1:make rotation between two pads when outputting data of ppdma input path requires reg_dac_1/0_data_sel = 1 0:no change"]
    #[inline(always)]
    pub fn pdma_alter_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - 1:start transaction for pdma path output 0:stop transaction for pdma path output"]
    #[inline(always)]
    pub fn pdma_trans(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1:make rotation between two pads when outputting data of ppdma input path requires reg_dac_1/0_data_sel = 1 0:no change"]
    #[inline(always)]
    pub fn pdma_alter_mode(&mut self) -> crate::BitWriter<'_, PDMA_CFG_SPEC> {
        <crate::BitWriter<'_, PDMA_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1:reset dac fifo 0:no change"]
    #[inline(always)]
    pub fn pdma_reset_fifo(&mut self) -> crate::BitWriter<'_, PDMA_CFG_SPEC> {
        <crate::BitWriter<'_, PDMA_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - 1:start transaction for pdma path output 0:stop transaction for pdma path output"]
    #[inline(always)]
    pub fn pdma_trans(&mut self) -> crate::BitWriter<'_, PDMA_CFG_SPEC> {
        <crate::BitWriter<'_, PDMA_CFG_SPEC>>::new(self, 2)
    }
}
#[doc = "`PDMA_CFG` register"]
pub struct PDMA_CFG_SPEC;
unsafe impl crate::RegisterSpec for PDMA_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
