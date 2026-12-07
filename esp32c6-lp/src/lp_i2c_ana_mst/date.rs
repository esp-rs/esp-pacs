#[doc = "Register `DATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DATE` writer"]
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
    #[doc = "Bits 0:27 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_ana_mast_i2c_mat_date(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0fff_ffff)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_ana_mast_i2c_mat_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:27 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_ana_mast_i2c_mat_date(&mut self) -> crate::FieldWriter<'_, DATE_SPEC, 28, u32> {
        <crate::FieldWriter<'_, DATE_SPEC, 28, u32>>::new(self, 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_i2c_ana_mast_i2c_mat_clk_en(&mut self) -> crate::BitWriter<'_, DATE_SPEC> {
        <crate::BitWriter<'_, DATE_SPEC>>::new(self, 28)
    }
}
#[doc = "`DATE` register"]
pub struct DATE_SPEC;
unsafe impl crate::RegisterSpec for DATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200_7301;
}
