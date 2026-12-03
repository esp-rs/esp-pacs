#[doc = "Register `GUSBCFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GUSBCFG` writer"]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn toutcal(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn phyif(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn ulpi_utmi_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn fsintf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn physel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn srpcap(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn hnpcap(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:13"]
    #[inline(always)]
    pub fn usbtrdtim(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x0f) as u8)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn termseldlpulse(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn txenddelay(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn forcehstmode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn forcedevmode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn corrupttxpkt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn toutcal(&mut self) -> crate::FieldWriter<'_, GUSBCFG_SPEC, 3> {
        <crate::FieldWriter<'_, GUSBCFG_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn phyif(&mut self) -> crate::BitWriter<'_, GUSBCFG_SPEC> {
        <crate::BitWriter<'_, GUSBCFG_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn fsintf(&mut self) -> crate::BitWriter<'_, GUSBCFG_SPEC> {
        <crate::BitWriter<'_, GUSBCFG_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn srpcap(&mut self) -> crate::BitWriter<'_, GUSBCFG_SPEC> {
        <crate::BitWriter<'_, GUSBCFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn hnpcap(&mut self) -> crate::BitWriter<'_, GUSBCFG_SPEC> {
        <crate::BitWriter<'_, GUSBCFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:13"]
    #[inline(always)]
    pub fn usbtrdtim(&mut self) -> crate::FieldWriter<'_, GUSBCFG_SPEC, 4> {
        <crate::FieldWriter<'_, GUSBCFG_SPEC, 4>>::new(self, 10)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn termseldlpulse(&mut self) -> crate::BitWriter<'_, GUSBCFG_SPEC> {
        <crate::BitWriter<'_, GUSBCFG_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn txenddelay(&mut self) -> crate::BitWriter<'_, GUSBCFG_SPEC> {
        <crate::BitWriter<'_, GUSBCFG_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn forcehstmode(&mut self) -> crate::BitWriter<'_, GUSBCFG_SPEC> {
        <crate::BitWriter<'_, GUSBCFG_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn forcedevmode(&mut self) -> crate::BitWriter<'_, GUSBCFG_SPEC> {
        <crate::BitWriter<'_, GUSBCFG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn corrupttxpkt(&mut self) -> crate::BitWriter<'_, GUSBCFG_SPEC> {
        <crate::BitWriter<'_, GUSBCFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`GUSBCFG` register"]
pub struct GUSBCFG_SPEC;
unsafe impl crate::RegisterSpec for GUSBCFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1440;
}
