#[doc = "Register `HOST_TRIGGER_REV` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HOST_TRIGGER_REV` writer"]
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
    #[doc = "Bit 0 - tx_trigger reverse. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn tx_trigger_rev_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - rx_trigger reverse. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn rx_trigger_rev_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - tx_trigger reverse. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn tx_trigger_rev_en(&mut self) -> crate::BitWriter<'_, HOST_TRIGGER_REV_SPEC> {
        <crate::BitWriter<'_, HOST_TRIGGER_REV_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - rx_trigger reverse. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn rx_trigger_rev_en(&mut self) -> crate::BitWriter<'_, HOST_TRIGGER_REV_SPEC> {
        <crate::BitWriter<'_, HOST_TRIGGER_REV_SPEC>>::new(self, 1)
    }
}
#[doc = "`HOST_TRIGGER_REV` register"]
pub struct HOST_TRIGGER_REV_SPEC;
unsafe impl crate::RegisterSpec for HOST_TRIGGER_REV_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
