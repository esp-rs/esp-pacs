#[doc = "Register `SLC_APBWIN_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLC_APBWIN_CONF` writer"]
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
    #[doc = "Bits 0:27 - *******Description***********"]
    #[inline(always)]
    pub fn slc_apbwin_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0fff_ffff)
    }
    #[doc = "Bit 28 - *******Description***********"]
    #[inline(always)]
    pub fn slc_apbwin_wr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - *******Description***********"]
    #[inline(always)]
    pub fn slc_apbwin_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:27 - *******Description***********"]
    #[inline(always)]
    pub fn slc_apbwin_addr(&mut self) -> crate::FieldWriter<'_, SLC_APBWIN_CONF_SPEC, 28, u32> {
        <crate::FieldWriter<'_, SLC_APBWIN_CONF_SPEC, 28, u32>>::new(self, 0)
    }
    #[doc = "Bit 28 - *******Description***********"]
    #[inline(always)]
    pub fn slc_apbwin_wr(&mut self) -> crate::BitWriter<'_, SLC_APBWIN_CONF_SPEC> {
        <crate::BitWriter<'_, SLC_APBWIN_CONF_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - *******Description***********"]
    #[inline(always)]
    pub fn slc_apbwin_start(&mut self) -> crate::BitWriter<'_, SLC_APBWIN_CONF_SPEC> {
        <crate::BitWriter<'_, SLC_APBWIN_CONF_SPEC>>::new(self, 29)
    }
}
#[doc = "`SLC_APBWIN_CONF` register"]
pub struct SLC_APBWIN_CONF_SPEC;
unsafe impl crate::RegisterSpec for SLC_APBWIN_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
