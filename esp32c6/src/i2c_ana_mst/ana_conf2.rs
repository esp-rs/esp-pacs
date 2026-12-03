#[doc = "Register `ANA_CONF2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ANA_CONF2` writer"]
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
    #[doc = "Bit 8 - Configures which I2C master the following analog modules uses. If the corresponding bit is set to 1, I2C0 master is used for communication; if set to 0, I2C1 master is used."]
    #[inline(always)]
    pub fn bias_mst_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures which I2C master the following analog modules uses. If the corresponding bit is set to 1, I2C0 master is used for communication; if set to 0, I2C1 master is used."]
    #[inline(always)]
    pub fn bbpll_mst_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures which I2C master the following analog modules uses. If the corresponding bit is set to 1, I2C0 master is used for communication; if set to 0, I2C1 master is used."]
    #[inline(always)]
    pub fn ulp_cal_mst_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Configures which I2C master the following analog modules uses. If the corresponding bit is set to 1, I2C0 master is used for communication; if set to 0, I2C1 master is used."]
    #[inline(always)]
    pub fn sar_i2c_mst_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures which I2C master the following analog modules uses. If the corresponding bit is set to 1, I2C0 master is used for communication; if set to 0, I2C1 master is used."]
    #[inline(always)]
    pub fn dig_reg_mst_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 16 - ?"]
    #[inline(always)]
    pub fn sar_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Clear to enable BBPLL"]
    #[inline(always)]
    pub fn bbpll_m(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - ?"]
    #[inline(always)]
    pub fn sar_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 24:31 - ?"]
    #[inline(always)]
    pub fn status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 8 - Configures which I2C master the following analog modules uses. If the corresponding bit is set to 1, I2C0 master is used for communication; if set to 0, I2C1 master is used."]
    #[inline(always)]
    pub fn bias_mst_sel(&mut self) -> crate::BitWriter<'_, ANA_CONF2_SPEC> {
        <crate::BitWriter<'_, ANA_CONF2_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures which I2C master the following analog modules uses. If the corresponding bit is set to 1, I2C0 master is used for communication; if set to 0, I2C1 master is used."]
    #[inline(always)]
    pub fn bbpll_mst_sel(&mut self) -> crate::BitWriter<'_, ANA_CONF2_SPEC> {
        <crate::BitWriter<'_, ANA_CONF2_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures which I2C master the following analog modules uses. If the corresponding bit is set to 1, I2C0 master is used for communication; if set to 0, I2C1 master is used."]
    #[inline(always)]
    pub fn ulp_cal_mst_sel(&mut self) -> crate::BitWriter<'_, ANA_CONF2_SPEC> {
        <crate::BitWriter<'_, ANA_CONF2_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures which I2C master the following analog modules uses. If the corresponding bit is set to 1, I2C0 master is used for communication; if set to 0, I2C1 master is used."]
    #[inline(always)]
    pub fn sar_i2c_mst_sel(&mut self) -> crate::BitWriter<'_, ANA_CONF2_SPEC> {
        <crate::BitWriter<'_, ANA_CONF2_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures which I2C master the following analog modules uses. If the corresponding bit is set to 1, I2C0 master is used for communication; if set to 0, I2C1 master is used."]
    #[inline(always)]
    pub fn dig_reg_mst_sel(&mut self) -> crate::BitWriter<'_, ANA_CONF2_SPEC> {
        <crate::BitWriter<'_, ANA_CONF2_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 16 - ?"]
    #[inline(always)]
    pub fn sar_force_pu(&mut self) -> crate::BitWriter<'_, ANA_CONF2_SPEC> {
        <crate::BitWriter<'_, ANA_CONF2_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Clear to enable BBPLL"]
    #[inline(always)]
    pub fn bbpll_m(&mut self) -> crate::BitWriter<'_, ANA_CONF2_SPEC> {
        <crate::BitWriter<'_, ANA_CONF2_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - ?"]
    #[inline(always)]
    pub fn sar_force_pd(&mut self) -> crate::BitWriter<'_, ANA_CONF2_SPEC> {
        <crate::BitWriter<'_, ANA_CONF2_SPEC>>::new(self, 18)
    }
}
#[doc = "`ANA_CONF2` register"]
pub struct ANA_CONF2_SPEC;
unsafe impl crate::RegisterSpec for ANA_CONF2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
