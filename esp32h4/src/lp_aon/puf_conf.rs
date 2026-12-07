#[doc = "Register `PUF_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PUF_CONF` writer"]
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
    #[doc = "Bit 0 - puf mem power switch control signal"]
    #[inline(always)]
    pub fn puf_sw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - iso enable signal for puf mem"]
    #[inline(always)]
    pub fn puf_iso_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - discharge signal for puf mem"]
    #[inline(always)]
    pub fn puf_mem_discharge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - puf mem power switch control signal"]
    #[inline(always)]
    pub fn puf_sw(&mut self) -> crate::BitWriter<'_, PUF_CONF_SPEC> {
        <crate::BitWriter<'_, PUF_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - iso enable signal for puf mem"]
    #[inline(always)]
    pub fn puf_iso_en(&mut self) -> crate::BitWriter<'_, PUF_CONF_SPEC> {
        <crate::BitWriter<'_, PUF_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - discharge signal for puf mem"]
    #[inline(always)]
    pub fn puf_mem_discharge(&mut self) -> crate::BitWriter<'_, PUF_CONF_SPEC> {
        <crate::BitWriter<'_, PUF_CONF_SPEC>>::new(self, 2)
    }
}
#[doc = "`PUF_CONF` register"]
pub struct PUF_CONF_SPEC;
unsafe impl crate::RegisterSpec for PUF_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
