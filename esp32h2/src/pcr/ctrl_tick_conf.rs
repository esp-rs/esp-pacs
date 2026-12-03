#[doc = "Register `CTRL_TICK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL_TICK_CONF` writer"]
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
    #[doc = "Bits 0:7 - ******* Description ***********"]
    #[inline(always)]
    pub fn xtal_tick_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - ******* Description ***********"]
    #[inline(always)]
    pub fn fosc_tick_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - ******* Description ***********"]
    #[inline(always)]
    pub fn tick_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - ******* Description ***********"]
    #[inline(always)]
    pub fn rst_tick_cnt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - ******* Description ***********"]
    #[inline(always)]
    pub fn xtal_tick_num(&mut self) -> crate::FieldWriter<'_, CTRL_TICK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, CTRL_TICK_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - ******* Description ***********"]
    #[inline(always)]
    pub fn fosc_tick_num(&mut self) -> crate::FieldWriter<'_, CTRL_TICK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, CTRL_TICK_CONF_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bit 16 - ******* Description ***********"]
    #[inline(always)]
    pub fn tick_enable(&mut self) -> crate::BitWriter<'_, CTRL_TICK_CONF_SPEC> {
        <crate::BitWriter<'_, CTRL_TICK_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - ******* Description ***********"]
    #[inline(always)]
    pub fn rst_tick_cnt(&mut self) -> crate::BitWriter<'_, CTRL_TICK_CONF_SPEC> {
        <crate::BitWriter<'_, CTRL_TICK_CONF_SPEC>>::new(self, 17)
    }
}
#[doc = "`CTRL_TICK_CONF` register"]
pub struct CTRL_TICK_CONF_SPEC;
unsafe impl crate::RegisterSpec for CTRL_TICK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_0727;
}
