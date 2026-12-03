#[doc = "Register `SDA_FILTER_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SDA_FILTER_CFG` writer"]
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
    #[doc = "Bits 0:2 - When input SCL's pulse width is smaller than this register value I2C ignores this pulse."]
    #[inline(always)]
    pub fn sda_filter_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - This is the filter enable bit for SDA."]
    #[inline(always)]
    pub fn sda_filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - When input SCL's pulse width is smaller than this register value I2C ignores this pulse."]
    #[inline(always)]
    pub fn sda_filter_thres(&mut self) -> crate::FieldWriter<'_, SDA_FILTER_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, SDA_FILTER_CFG_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3 - This is the filter enable bit for SDA."]
    #[inline(always)]
    pub fn sda_filter_en(&mut self) -> crate::BitWriter<'_, SDA_FILTER_CFG_SPEC> {
        <crate::BitWriter<'_, SDA_FILTER_CFG_SPEC>>::new(self, 3)
    }
}
#[doc = "`SDA_FILTER_CFG` register"]
pub struct SDA_FILTER_CFG_SPEC;
unsafe impl crate::RegisterSpec for SDA_FILTER_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08;
}
