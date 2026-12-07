#[doc = "Register `FILTER_RAN_HIGH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER_RAN_HIGH` writer"]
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
    #[doc = "Bits 0:28 - Range filter High threshold. The identifier format is the same as in IDENTIFIER_W of TXT buffer or RX buffer. If Range filter is not supported, writes to this register have no effect and read will return all Zeroes."]
    #[inline(always)]
    pub fn bit_ran_high_val(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x1fff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:28 - Range filter High threshold. The identifier format is the same as in IDENTIFIER_W of TXT buffer or RX buffer. If Range filter is not supported, writes to this register have no effect and read will return all Zeroes."]
    #[inline(always)]
    pub fn bit_ran_high_val(&mut self) -> crate::FieldWriter<'_, FILTER_RAN_HIGH_SPEC, 29, u32> {
        <crate::FieldWriter<'_, FILTER_RAN_HIGH_SPEC, 29, u32>>::new(self, 0)
    }
}
#[doc = "`FILTER_RAN_HIGH` register"]
pub struct FILTER_RAN_HIGH_SPEC;
unsafe impl crate::RegisterSpec for FILTER_RAN_HIGH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
