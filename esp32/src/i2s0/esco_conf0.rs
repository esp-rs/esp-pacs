#[doc = "Register `ESCO_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ESCO_CONF0` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn esco_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn esco_chan_mod(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn esco_cvsd_dec_pack_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:7"]
    #[inline(always)]
    pub fn esco_cvsd_pack_len_8k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn esco_cvsd_inf_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn cvsd_dec_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn cvsd_dec_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn plc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn plc2dma_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn esco_en(&mut self) -> crate::BitWriter<'_, ESCO_CONF0_SPEC> {
        <crate::BitWriter<'_, ESCO_CONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn esco_chan_mod(&mut self) -> crate::BitWriter<'_, ESCO_CONF0_SPEC> {
        <crate::BitWriter<'_, ESCO_CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn esco_cvsd_dec_pack_err(&mut self) -> crate::BitWriter<'_, ESCO_CONF0_SPEC> {
        <crate::BitWriter<'_, ESCO_CONF0_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:7"]
    #[inline(always)]
    pub fn esco_cvsd_pack_len_8k(&mut self) -> crate::FieldWriter<'_, ESCO_CONF0_SPEC, 5> {
        <crate::FieldWriter<'_, ESCO_CONF0_SPEC, 5>>::new(self, 3)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn esco_cvsd_inf_en(&mut self) -> crate::BitWriter<'_, ESCO_CONF0_SPEC> {
        <crate::BitWriter<'_, ESCO_CONF0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn cvsd_dec_start(&mut self) -> crate::BitWriter<'_, ESCO_CONF0_SPEC> {
        <crate::BitWriter<'_, ESCO_CONF0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn cvsd_dec_reset(&mut self) -> crate::BitWriter<'_, ESCO_CONF0_SPEC> {
        <crate::BitWriter<'_, ESCO_CONF0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn plc_en(&mut self) -> crate::BitWriter<'_, ESCO_CONF0_SPEC> {
        <crate::BitWriter<'_, ESCO_CONF0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn plc2dma_en(&mut self) -> crate::BitWriter<'_, ESCO_CONF0_SPEC> {
        <crate::BitWriter<'_, ESCO_CONF0_SPEC>>::new(self, 12)
    }
}
#[doc = "`ESCO_CONF0` register"]
pub struct ESCO_CONF0_SPEC;
unsafe impl crate::RegisterSpec for ESCO_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
