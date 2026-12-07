#[doc = "Register `DCFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DCFG` writer"]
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
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn nzstsouthshk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn ena32khzsusp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:10"]
    #[inline(always)]
    pub fn devaddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x7f) as u8)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn perfrlint(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn endevoutnak(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn xcvrdly(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn erraticintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 18:22"]
    #[inline(always)]
    pub fn epmiscnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x1f) as u8)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn descdma(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:25"]
    #[inline(always)]
    pub fn perschintvl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:31"]
    #[inline(always)]
    pub fn resvalid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn nzstsouthshk(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn ena32khzsusp(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:10"]
    #[inline(always)]
    pub fn devaddr(&mut self) -> crate::FieldWriter<'_, DCFG_SPEC, 7, u8, crate::Safe> {
        <crate::FieldWriter<'_, DCFG_SPEC, 7, u8, crate::Safe>>::new(self, 4)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn perfrlint(&mut self) -> crate::FieldWriter<'_, DCFG_SPEC, 2, u8, crate::Safe> {
        <crate::FieldWriter<'_, DCFG_SPEC, 2, u8, crate::Safe>>::new(self, 11)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn endevoutnak(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn xcvrdly(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn erraticintmsk(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 18:22"]
    #[inline(always)]
    pub fn epmiscnt(&mut self) -> crate::FieldWriter<'_, DCFG_SPEC, 5> {
        <crate::FieldWriter<'_, DCFG_SPEC, 5>>::new(self, 18)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn descdma(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 23)
    }
    #[doc = "Bits 24:25"]
    #[inline(always)]
    pub fn perschintvl(&mut self) -> crate::FieldWriter<'_, DCFG_SPEC, 2> {
        <crate::FieldWriter<'_, DCFG_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:31"]
    #[inline(always)]
    pub fn resvalid(&mut self) -> crate::FieldWriter<'_, DCFG_SPEC, 6> {
        <crate::FieldWriter<'_, DCFG_SPEC, 6>>::new(self, 26)
    }
}
#[doc = "`DCFG` register"]
pub struct DCFG_SPEC;
unsafe impl crate::RegisterSpec for DCFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0810_0000;
}
