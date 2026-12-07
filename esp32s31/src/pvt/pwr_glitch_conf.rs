#[doc = "Register `PWR_GLITCH_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PWR_GLITCH_CONF` writer"]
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
    #[doc = "Bit 0 - needs field desc"]
    #[inline(always)]
    pub fn glitch_efuse_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - needs field desc"]
    #[inline(always)]
    pub fn glitch_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:8 - needs field desc"]
    #[inline(always)]
    pub fn glitch_cell_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x7f) as u8)
    }
    #[doc = "Bits 9:24 - needs field desc"]
    #[inline(always)]
    pub fn glitch_limit(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - needs field desc"]
    #[inline(always)]
    pub fn glitch_efuse_ctrl(&mut self) -> crate::BitWriter<'_, PWR_GLITCH_CONF_SPEC> {
        <crate::BitWriter<'_, PWR_GLITCH_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - needs field desc"]
    #[inline(always)]
    pub fn glitch_en(&mut self) -> crate::BitWriter<'_, PWR_GLITCH_CONF_SPEC> {
        <crate::BitWriter<'_, PWR_GLITCH_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:8 - needs field desc"]
    #[inline(always)]
    pub fn glitch_cell_sel(&mut self) -> crate::FieldWriter<'_, PWR_GLITCH_CONF_SPEC, 7> {
        <crate::FieldWriter<'_, PWR_GLITCH_CONF_SPEC, 7>>::new(self, 2)
    }
    #[doc = "Bits 9:24 - needs field desc"]
    #[inline(always)]
    pub fn glitch_limit(&mut self) -> crate::FieldWriter<'_, PWR_GLITCH_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, PWR_GLITCH_CONF_SPEC, 16, u16>>::new(self, 9)
    }
}
#[doc = "`PWR_GLITCH_CONF` register"]
pub struct PWR_GLITCH_CONF_SPEC;
unsafe impl crate::RegisterSpec for PWR_GLITCH_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_fe01;
}
