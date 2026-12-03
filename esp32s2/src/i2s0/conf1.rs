#[doc = "Register `CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF1` writer"]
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
    #[doc = "Bits 0:2 - Compress/Decompress module configuration bits. 0: decompress transmitted data 1:compress transmitted data"]
    #[inline(always)]
    pub fn tx_pcm_conf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - Set this bit to bypass Compress/Decompress module for transmitted data."]
    #[inline(always)]
    pub fn tx_pcm_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - Compress/Decompress module configuration bits. 0: decompress received data 1:compress received data"]
    #[inline(always)]
    pub fn rx_pcm_conf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - Set this bit to bypass Compress/Decompress module for received data."]
    #[inline(always)]
    pub fn rx_pcm_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set this bit to stop the output of BCK signal and WS signal when TX FIFO is empty."]
    #[inline(always)]
    pub fn tx_stop_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved."]
    #[inline(always)]
    pub fn tx_zeros_rm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Compress/Decompress module configuration bits. 0: decompress transmitted data 1:compress transmitted data"]
    #[inline(always)]
    pub fn tx_pcm_conf(&mut self) -> crate::FieldWriter<'_, CONF1_SPEC, 3> {
        <crate::FieldWriter<'_, CONF1_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3 - Set this bit to bypass Compress/Decompress module for transmitted data."]
    #[inline(always)]
    pub fn tx_pcm_bypass(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:6 - Compress/Decompress module configuration bits. 0: decompress received data 1:compress received data"]
    #[inline(always)]
    pub fn rx_pcm_conf(&mut self) -> crate::FieldWriter<'_, CONF1_SPEC, 3> {
        <crate::FieldWriter<'_, CONF1_SPEC, 3>>::new(self, 4)
    }
    #[doc = "Bit 7 - Set this bit to bypass Compress/Decompress module for received data."]
    #[inline(always)]
    pub fn rx_pcm_bypass(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set this bit to stop the output of BCK signal and WS signal when TX FIFO is empty."]
    #[inline(always)]
    pub fn tx_stop_en(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved."]
    #[inline(always)]
    pub fn tx_zeros_rm_en(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 9)
    }
}
#[doc = "`CONF1` register"]
pub struct CONF1_SPEC;
unsafe impl crate::RegisterSpec for CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x89;
}
