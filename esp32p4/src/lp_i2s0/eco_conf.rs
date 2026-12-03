#[doc = "Register `ECO_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ECO_CONF` writer"]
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
    #[doc = "Bit 0 - enable rdn counter bit"]
    #[inline(always)]
    pub fn rdn_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - rdn result"]
    #[inline(always)]
    pub fn rdn_result(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - enable rdn counter bit"]
    #[inline(always)]
    pub fn rdn_ena(&mut self) -> crate::BitWriter<'_, ECO_CONF_SPEC> {
        <crate::BitWriter<'_, ECO_CONF_SPEC>>::new(self, 0)
    }
}
#[doc = "`ECO_CONF` register"]
pub struct ECO_CONF_SPEC;
unsafe impl crate::RegisterSpec for ECO_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
