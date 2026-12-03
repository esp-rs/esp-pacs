#[doc = "Register `OUT_PERI_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_PERI_SEL` writer"]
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
    #[doc = "Bits 0:5 - Configures the peripheral connected to TX channel 0.\\\\ 0: I3C\\\\ 1: Dummy\\\\ 2: UHCI0\\\\ 3: I2S0\\\\ 4: I2S1\\\\ 5: I2S2\\\\ 6: Dummy\\\\ 7: Dummy\\\\ 8: ADC_DAC\\\\ 9: Dummy\\\\ 10: RMT\\\\ 11~15: Dummy\\\\"]
    #[inline(always)]
    pub fn peri_out_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Configures the peripheral connected to TX channel 0.\\\\ 0: I3C\\\\ 1: Dummy\\\\ 2: UHCI0\\\\ 3: I2S0\\\\ 4: I2S1\\\\ 5: I2S2\\\\ 6: Dummy\\\\ 7: Dummy\\\\ 8: ADC_DAC\\\\ 9: Dummy\\\\ 10: RMT\\\\ 11~15: Dummy\\\\"]
    #[inline(always)]
    pub fn peri_out_sel(&mut self) -> crate::FieldWriter<'_, OUT_PERI_SEL_SPEC, 6> {
        <crate::FieldWriter<'_, OUT_PERI_SEL_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`OUT_PERI_SEL` register"]
pub struct OUT_PERI_SEL_SPEC;
unsafe impl crate::RegisterSpec for OUT_PERI_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3f;
}
