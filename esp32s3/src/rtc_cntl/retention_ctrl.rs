#[doc = "Register `RETENTION_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RETENTION_CTRL` writer"]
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
    #[doc = "Bits 10:13 - No public"]
    #[inline(always)]
    pub fn retention_tag_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x0f) as u8)
    }
    #[doc = "Bits 14:15 - congfigure retention target cpu and/or tag"]
    #[inline(always)]
    pub fn retention_target(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bit 16 - No public"]
    #[inline(always)]
    pub fn retention_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:19 - wait retention done cycle"]
    #[inline(always)]
    pub fn retention_done_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bits 20:23 - wait clk off cycle"]
    #[inline(always)]
    pub fn retention_clkoff_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bit 24 - enable retention"]
    #[inline(always)]
    pub fn retention_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:31 - wait cycles for rention operation"]
    #[inline(always)]
    pub fn retention_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 10:13 - No public"]
    #[inline(always)]
    pub fn retention_tag_mode(&mut self) -> crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 4>>::new(self, 10)
    }
    #[doc = "Bits 14:15 - congfigure retention target cpu and/or tag"]
    #[inline(always)]
    pub fn retention_target(&mut self) -> crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bit 16 - No public"]
    #[inline(always)]
    pub fn retention_clk_sel(&mut self) -> crate::BitWriter<'_, RETENTION_CTRL_SPEC> {
        <crate::BitWriter<'_, RETENTION_CTRL_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:19 - wait retention done cycle"]
    #[inline(always)]
    pub fn retention_done_wait(&mut self) -> crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 3>>::new(self, 17)
    }
    #[doc = "Bits 20:23 - wait clk off cycle"]
    #[inline(always)]
    pub fn retention_clkoff_wait(&mut self) -> crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 4>>::new(self, 20)
    }
    #[doc = "Bit 24 - enable retention"]
    #[inline(always)]
    pub fn retention_en(&mut self) -> crate::BitWriter<'_, RETENTION_CTRL_SPEC> {
        <crate::BitWriter<'_, RETENTION_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:31 - wait cycles for rention operation"]
    #[inline(always)]
    pub fn retention_wait(&mut self) -> crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 7> {
        <crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 7>>::new(self, 25)
    }
}
#[doc = "`RETENTION_CTRL` register"]
pub struct RETENTION_CTRL_SPEC;
unsafe impl crate::RegisterSpec for RETENTION_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2834_0000;
}
