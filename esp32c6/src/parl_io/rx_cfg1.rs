#[doc = "Register `RX_CFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_CFG1` writer"]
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
    #[doc = "Bit 3 - Write 1 to enable timeout count to generate error eof."]
    #[inline(always)]
    pub fn rx_timeout_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 12:15 - Configures rx external enable signal selection from 16 data lines."]
    #[inline(always)]
    pub fn rx_ext_en_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:31 - Configures rx threshold of timeout counter."]
    #[inline(always)]
    pub fn rx_timeout_threshold(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2 - Write 1 to update rx register configuration signals."]
    #[inline(always)]
    pub fn rx_reg_update(&mut self) -> crate::BitWriter<'_, RX_CFG1_SPEC> {
        <crate::BitWriter<'_, RX_CFG1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to enable timeout count to generate error eof."]
    #[inline(always)]
    pub fn rx_timeout_en(&mut self) -> crate::BitWriter<'_, RX_CFG1_SPEC> {
        <crate::BitWriter<'_, RX_CFG1_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 12:15 - Configures rx external enable signal selection from 16 data lines."]
    #[inline(always)]
    pub fn rx_ext_en_sel(&mut self) -> crate::FieldWriter<'_, RX_CFG1_SPEC, 4> {
        <crate::FieldWriter<'_, RX_CFG1_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bits 16:31 - Configures rx threshold of timeout counter."]
    #[inline(always)]
    pub fn rx_timeout_threshold(&mut self) -> crate::FieldWriter<'_, RX_CFG1_SPEC, 16, u16> {
        <crate::FieldWriter<'_, RX_CFG1_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`RX_CFG1` register"]
pub struct RX_CFG1_SPEC;
unsafe impl crate::RegisterSpec for RX_CFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0fff_f008;
}
