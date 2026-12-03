#[doc = "Register `PHY_TX_TRIGGERS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PHY_TX_TRIGGERS` writer"]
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
    #[doc = "Bits 0:3 - NA"]
    #[inline(always)]
    pub fn phy_tx_triggers(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - NA"]
    #[inline(always)]
    pub fn phy_tx_triggers(&mut self) -> crate::FieldWriter<'_, PHY_TX_TRIGGERS_SPEC, 4> {
        <crate::FieldWriter<'_, PHY_TX_TRIGGERS_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`PHY_TX_TRIGGERS` register"]
pub struct PHY_TX_TRIGGERS_SPEC;
unsafe impl crate::RegisterSpec for PHY_TX_TRIGGERS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
