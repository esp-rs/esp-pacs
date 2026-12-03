#[doc = "Register `RX_FILT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_FILT` writer"]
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
    #[doc = "Bits 0:7 - Configures the width of a pulse to be filtered.\\\\Measurement unit: UART Core's clock cycle.\\\\Pulses whose width is lower than this value will be ignored."]
    #[inline(always)]
    pub fn glitch_filt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Configures whether or not to enable RX signal filter.\\\\ 0: Disable\\\\ 1: Enable"]
    #[inline(always)]
    pub fn glitch_filt_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the width of a pulse to be filtered.\\\\Measurement unit: UART Core's clock cycle.\\\\Pulses whose width is lower than this value will be ignored."]
    #[inline(always)]
    pub fn glitch_filt(&mut self) -> crate::FieldWriter<'_, RX_FILT_SPEC, 8> {
        <crate::FieldWriter<'_, RX_FILT_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - Configures whether or not to enable RX signal filter.\\\\ 0: Disable\\\\ 1: Enable"]
    #[inline(always)]
    pub fn glitch_filt_en(&mut self) -> crate::BitWriter<'_, RX_FILT_SPEC> {
        <crate::BitWriter<'_, RX_FILT_SPEC>>::new(self, 8)
    }
}
#[doc = "`RX_FILT` register"]
pub struct RX_FILT_SPEC;
unsafe impl crate::RegisterSpec for RX_FILT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08;
}
