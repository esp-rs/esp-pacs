#[doc = "Register `I2C0_DATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `I2C0_DATA` writer"]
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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_ana_mast_i2c0_rdata(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:10 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_ana_mast_i2c0_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bit 11 - need des"]
    #[inline(always)]
    pub fn lp_i2c_ana_mast_i2c_mst_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 8:10 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_ana_mast_i2c0_clk_sel(&mut self) -> crate::FieldWriter<'_, I2C0_DATA_SPEC, 3> {
        <crate::FieldWriter<'_, I2C0_DATA_SPEC, 3>>::new(self, 8)
    }
    #[doc = "Bit 11 - need des"]
    #[inline(always)]
    pub fn lp_i2c_ana_mast_i2c_mst_sel(&mut self) -> crate::BitWriter<'_, I2C0_DATA_SPEC> {
        <crate::BitWriter<'_, I2C0_DATA_SPEC>>::new(self, 11)
    }
}
#[doc = "`I2C0_DATA` register"]
pub struct I2C0_DATA_SPEC;
unsafe impl crate::RegisterSpec for I2C0_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0900;
}
