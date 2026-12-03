#[doc = "Register `SCL_SP_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCL_SP_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to send out SCL pulses when I2C master is IDLE. The number of pulses equals to I2C_SCL_RST_SLV_NUM\\[4:0\\]."]
    #[inline(always)]
    pub fn scl_rst_slv_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:5 - Configure the pulses of SCL generated in I2C Master mode. \\\\ Valid when I2C_SCL_RST_SLV_EN is 1.\\\\ Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn scl_rst_slv_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x1f) as u8)
    }
    #[doc = "Bit 6 - Configures whether or not to power down the I2C output SCL line. \\\\ 0: Not power down\\\\ 1: Power down\\\\ Valid only when I2C_SCL_FORCE_OUT is 1."]
    #[inline(always)]
    pub fn scl_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to power down the I2C output SDA line. \\\\ 0: Not power down\\\\ 1: Power down\\\\ Valid only when I2C_SDA_FORCE_OUT is 1."]
    #[inline(always)]
    pub fn sda_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to send out SCL pulses when I2C master is IDLE. The number of pulses equals to I2C_SCL_RST_SLV_NUM\\[4:0\\]."]
    #[inline(always)]
    pub fn scl_rst_slv_en(&mut self) -> crate::BitWriter<'_, SCL_SP_CONF_SPEC> {
        <crate::BitWriter<'_, SCL_SP_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:5 - Configure the pulses of SCL generated in I2C Master mode. \\\\ Valid when I2C_SCL_RST_SLV_EN is 1.\\\\ Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn scl_rst_slv_num(&mut self) -> crate::FieldWriter<'_, SCL_SP_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, SCL_SP_CONF_SPEC, 5>>::new(self, 1)
    }
    #[doc = "Bit 6 - Configures whether or not to power down the I2C output SCL line. \\\\ 0: Not power down\\\\ 1: Power down\\\\ Valid only when I2C_SCL_FORCE_OUT is 1."]
    #[inline(always)]
    pub fn scl_pd_en(&mut self) -> crate::BitWriter<'_, SCL_SP_CONF_SPEC> {
        <crate::BitWriter<'_, SCL_SP_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to power down the I2C output SDA line. \\\\ 0: Not power down\\\\ 1: Power down\\\\ Valid only when I2C_SDA_FORCE_OUT is 1."]
    #[inline(always)]
    pub fn sda_pd_en(&mut self) -> crate::BitWriter<'_, SCL_SP_CONF_SPEC> {
        <crate::BitWriter<'_, SCL_SP_CONF_SPEC>>::new(self, 7)
    }
}
#[doc = "`SCL_SP_CONF` register"]
pub struct SCL_SP_CONF_SPEC;
unsafe impl crate::RegisterSpec for SCL_SP_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
