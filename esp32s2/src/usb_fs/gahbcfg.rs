#[doc = "Register `GAHBCFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GAHBCFG` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn glbllntrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:4"]
    #[inline(always)]
    pub fn hbstlen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x0f) as u8)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn dmaen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn nptxfemplvl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn ptxfemplvl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn remmemsupp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn notialldmawrit(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn ahbsingle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn invdescendianess(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn glbllntrmsk(&mut self) -> crate::BitWriter<'_, GAHBCFG_SPEC> {
        <crate::BitWriter<'_, GAHBCFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:4"]
    #[inline(always)]
    pub fn hbstlen(&mut self) -> crate::FieldWriter<'_, GAHBCFG_SPEC, 4> {
        <crate::FieldWriter<'_, GAHBCFG_SPEC, 4>>::new(self, 1)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn dmaen(&mut self) -> crate::BitWriter<'_, GAHBCFG_SPEC> {
        <crate::BitWriter<'_, GAHBCFG_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn nptxfemplvl(&mut self) -> crate::BitWriter<'_, GAHBCFG_SPEC> {
        <crate::BitWriter<'_, GAHBCFG_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn ptxfemplvl(&mut self) -> crate::BitWriter<'_, GAHBCFG_SPEC> {
        <crate::BitWriter<'_, GAHBCFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn remmemsupp(&mut self) -> crate::BitWriter<'_, GAHBCFG_SPEC> {
        <crate::BitWriter<'_, GAHBCFG_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn notialldmawrit(&mut self) -> crate::BitWriter<'_, GAHBCFG_SPEC> {
        <crate::BitWriter<'_, GAHBCFG_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn ahbsingle(&mut self) -> crate::BitWriter<'_, GAHBCFG_SPEC> {
        <crate::BitWriter<'_, GAHBCFG_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn invdescendianess(&mut self) -> crate::BitWriter<'_, GAHBCFG_SPEC> {
        <crate::BitWriter<'_, GAHBCFG_SPEC>>::new(self, 24)
    }
}
#[doc = "`GAHBCFG` register"]
pub struct GAHBCFG_SPEC;
unsafe impl crate::RegisterSpec for GAHBCFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
