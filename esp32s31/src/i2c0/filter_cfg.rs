#[doc = "Register `FILTER_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER_CFG` writer"]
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
    #[doc = "Bits 0:3 - Configures the threshold pulse width to be filtered on SCL. When a pulse on the SCL input has smaller width than this register value, the I2C controller will ignore that pulse. Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn scl_filter_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Configures the threshold pulse width to be filtered on SDA. When a pulse on the SDA input has smaller width than this register value, the I2C controller will ignore that pulse. Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn sda_filter_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - Configures whether to enable the filter function for SCL. \\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn scl_filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether to enable the filter function for SDA. \\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn sda_filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures the threshold pulse width to be filtered on SCL. When a pulse on the SCL input has smaller width than this register value, the I2C controller will ignore that pulse. Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn scl_filter_thres(&mut self) -> crate::FieldWriter<'_, FILTER_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, FILTER_CFG_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Configures the threshold pulse width to be filtered on SDA. When a pulse on the SDA input has smaller width than this register value, the I2C controller will ignore that pulse. Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn sda_filter_thres(&mut self) -> crate::FieldWriter<'_, FILTER_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, FILTER_CFG_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bit 8 - Configures whether to enable the filter function for SCL. \\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn scl_filter_en(&mut self) -> crate::BitWriter<'_, FILTER_CFG_SPEC> {
        <crate::BitWriter<'_, FILTER_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether to enable the filter function for SDA. \\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn sda_filter_en(&mut self) -> crate::BitWriter<'_, FILTER_CFG_SPEC> {
        <crate::BitWriter<'_, FILTER_CFG_SPEC>>::new(self, 9)
    }
}
#[doc = "`FILTER_CFG` register"]
pub struct FILTER_CFG_SPEC;
unsafe impl crate::RegisterSpec for FILTER_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0300;
}
