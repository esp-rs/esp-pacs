#[doc = "Register `HCFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HCFG` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn fslspclksel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn fslssupp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn ena32khzs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn descdma(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:25"]
    #[inline(always)]
    pub fn frlisten(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn perschedena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn modechtimen(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn fslspclksel(&mut self) -> crate::FieldWriter<'_, HCFG_SPEC, 2> {
        <crate::FieldWriter<'_, HCFG_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn fslssupp(&mut self) -> crate::BitWriter<'_, HCFG_SPEC> {
        <crate::BitWriter<'_, HCFG_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn ena32khzs(&mut self) -> crate::BitWriter<'_, HCFG_SPEC> {
        <crate::BitWriter<'_, HCFG_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn descdma(&mut self) -> crate::BitWriter<'_, HCFG_SPEC> {
        <crate::BitWriter<'_, HCFG_SPEC>>::new(self, 23)
    }
    #[doc = "Bits 24:25"]
    #[inline(always)]
    pub fn frlisten(&mut self) -> crate::FieldWriter<'_, HCFG_SPEC, 2> {
        <crate::FieldWriter<'_, HCFG_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn perschedena(&mut self) -> crate::BitWriter<'_, HCFG_SPEC> {
        <crate::BitWriter<'_, HCFG_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn modechtimen(&mut self) -> crate::BitWriter<'_, HCFG_SPEC> {
        <crate::BitWriter<'_, HCFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`HCFG` register"]
pub struct HCFG_SPEC;
unsafe impl crate::RegisterSpec for HCFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
