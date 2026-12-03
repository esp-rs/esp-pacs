#[doc = "Register `ARB_TIMEOUT_RX` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ARB_TIMEOUT_RX` writer"]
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
    #[doc = "Bits 0:15 - Configures the time slot for RX. Measurement unit: AHB bus clock cycle."]
    #[inline(always)]
    pub fn arb_timeout_rx(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Configures the time slot for RX. Measurement unit: AHB bus clock cycle."]
    #[inline(always)]
    pub fn arb_timeout_rx(&mut self) -> crate::FieldWriter<'_, ARB_TIMEOUT_RX_SPEC, 16, u16> {
        <crate::FieldWriter<'_, ARB_TIMEOUT_RX_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`ARB_TIMEOUT_RX` register"]
pub struct ARB_TIMEOUT_RX_SPEC;
unsafe impl crate::RegisterSpec for ARB_TIMEOUT_RX_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
