#[doc = "Register `CHANNEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CHANNEL` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn hop(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn sec_hop(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn rx_multi_ch_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:23"]
    #[inline(always)]
    pub fn rx_wait_premable_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x7f) as u8)
    }
    #[doc = "Bits 24:25"]
    #[inline(always)]
    pub fn rx_preamble_pattern_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn pri_ch_i2c_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn sec_ch_i2c_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn fast_freqhop_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn freq_base_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn hop(&mut self) -> crate::FieldWriter<'_, CHANNEL_SPEC, 8> {
        <crate::FieldWriter<'_, CHANNEL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn sec_hop(&mut self) -> crate::FieldWriter<'_, CHANNEL_SPEC, 8> {
        <crate::FieldWriter<'_, CHANNEL_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn rx_multi_ch_en(&mut self) -> crate::BitWriter<'_, CHANNEL_SPEC> {
        <crate::BitWriter<'_, CHANNEL_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:23"]
    #[inline(always)]
    pub fn rx_wait_premable_time(&mut self) -> crate::FieldWriter<'_, CHANNEL_SPEC, 7> {
        <crate::FieldWriter<'_, CHANNEL_SPEC, 7>>::new(self, 17)
    }
    #[doc = "Bits 24:25"]
    #[inline(always)]
    pub fn rx_preamble_pattern_sel(&mut self) -> crate::FieldWriter<'_, CHANNEL_SPEC, 2> {
        <crate::FieldWriter<'_, CHANNEL_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn pri_ch_i2c_sel(&mut self) -> crate::BitWriter<'_, CHANNEL_SPEC> {
        <crate::BitWriter<'_, CHANNEL_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn sec_ch_i2c_sel(&mut self) -> crate::BitWriter<'_, CHANNEL_SPEC> {
        <crate::BitWriter<'_, CHANNEL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn fast_freqhop_ena(&mut self) -> crate::BitWriter<'_, CHANNEL_SPEC> {
        <crate::BitWriter<'_, CHANNEL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn freq_base_sel(&mut self) -> crate::BitWriter<'_, CHANNEL_SPEC> {
        <crate::BitWriter<'_, CHANNEL_SPEC>>::new(self, 29)
    }
}
#[doc = "`CHANNEL` register"]
pub struct CHANNEL_SPEC;
unsafe impl crate::RegisterSpec for CHANNEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
