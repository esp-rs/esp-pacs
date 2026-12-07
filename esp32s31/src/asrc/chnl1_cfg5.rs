#[doc = "Register `CHNL1_CFG5` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CHNL1_CFG5` writer"]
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
    #[doc = "Bit 0 - Set this bit to enable in data byte counter."]
    #[inline(always)]
    pub fn chnl1_in_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 8:31 - Write the bits to specify the data byte numbers of data from the DMA"]
    #[inline(always)]
    pub fn chnl1_in_len(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to enable in data byte counter."]
    #[inline(always)]
    pub fn chnl1_in_cnt_ena(&mut self) -> crate::BitWriter<'_, CHNL1_CFG5_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG5_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to clear in data byte counter."]
    #[inline(always)]
    pub fn chnl1_in_cnt_clr(&mut self) -> crate::BitWriter<'_, CHNL1_CFG5_SPEC> {
        <crate::BitWriter<'_, CHNL1_CFG5_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 8:31 - Write the bits to specify the data byte numbers of data from the DMA"]
    #[inline(always)]
    pub fn chnl1_in_len(&mut self) -> crate::FieldWriter<'_, CHNL1_CFG5_SPEC, 24, u32> {
        <crate::FieldWriter<'_, CHNL1_CFG5_SPEC, 24, u32>>::new(self, 8)
    }
}
#[doc = "`CHNL1_CFG5` register"]
pub struct CHNL1_CFG5_SPEC;
unsafe impl crate::RegisterSpec for CHNL1_CFG5_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
