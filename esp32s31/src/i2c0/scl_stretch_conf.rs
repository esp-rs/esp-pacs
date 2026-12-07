#[doc = "Register `SCL_STRETCH_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCL_STRETCH_CONF` writer"]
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
    #[doc = "Bits 0:9 - Configures the time period to release the SCL line from stretching to avoid timing violation. Usually it should be larger than the SDA setup time.\\\\ Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn stretch_protect_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 10 - Configures whether to enable slave SCL stretch function. The SCL output line will be stretched low when I2C_SLAVE_SCL_STRETCH_EN is 1 and stretch event happens. The stretch cause can be seen in I2C_STRETCH_CAUSE.\\\\ 0: Disable \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn slave_scl_stretch_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures whether to enable the function for slave to control ACK level.\\\\ 0: Disable \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn slave_byte_ack_ctl_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Configures the ACK level when slave controlling ACK level function enables.\\\\ 0: Low level\\\\ 1: High level \\\\"]
    #[inline(always)]
    pub fn slave_byte_ack_lvl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - Configures the time period to release the SCL line from stretching to avoid timing violation. Usually it should be larger than the SDA setup time.\\\\ Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn stretch_protect_num(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_STRETCH_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, SCL_STRETCH_CONF_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bit 10 - Configures whether to enable slave SCL stretch function. The SCL output line will be stretched low when I2C_SLAVE_SCL_STRETCH_EN is 1 and stretch event happens. The stretch cause can be seen in I2C_STRETCH_CAUSE.\\\\ 0: Disable \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn slave_scl_stretch_en(&mut self) -> crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC> {
        <crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures whether or not to clear the I2C slave SCL stretch function.\\\\ 0: No effect \\\\ 1: Clear\\\\"]
    #[inline(always)]
    pub fn slave_scl_stretch_clr(&mut self) -> crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC> {
        <crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether to enable the function for slave to control ACK level.\\\\ 0: Disable \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn slave_byte_ack_ctl_en(&mut self) -> crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC> {
        <crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures the ACK level when slave controlling ACK level function enables.\\\\ 0: Low level\\\\ 1: High level \\\\"]
    #[inline(always)]
    pub fn slave_byte_ack_lvl(&mut self) -> crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC> {
        <crate::BitWriter<'_, SCL_STRETCH_CONF_SPEC>>::new(self, 13)
    }
}
#[doc = "`SCL_STRETCH_CONF` register"]
pub struct SCL_STRETCH_CONF_SPEC;
unsafe impl crate::RegisterSpec for SCL_STRETCH_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
