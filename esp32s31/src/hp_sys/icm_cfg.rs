#[doc = "Register `ICM_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ICM_CFG` writer"]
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
    #[doc = "Bits 0:2 - 0:mean master can acess slave , 1:mean master can not rd slave ,will returen decerro on axi bus"]
    #[inline(always)]
    pub fn icm_dis_rd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - 0:mean master can acess slave , 1:mean master can not wr slave ,will returen decerro on axi bus"]
    #[inline(always)]
    pub fn icm_dis_wr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - axi_matrix slave ,0: non-secure, 1: secure , total 3 slave."]
    #[inline(always)]
    pub fn secure(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - 0:mean master can acess slave , 1:mean master can not rd slave ,will returen decerro on axi bus"]
    #[inline(always)]
    pub fn icm_dis_rd(&mut self) -> crate::FieldWriter<'_, ICM_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, ICM_CFG_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - 0:mean master can acess slave , 1:mean master can not wr slave ,will returen decerro on axi bus"]
    #[inline(always)]
    pub fn icm_dis_wr(&mut self) -> crate::FieldWriter<'_, ICM_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, ICM_CFG_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:8 - axi_matrix slave ,0: non-secure, 1: secure , total 3 slave."]
    #[inline(always)]
    pub fn secure(&mut self) -> crate::FieldWriter<'_, ICM_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, ICM_CFG_SPEC, 3>>::new(self, 6)
    }
}
#[doc = "`ICM_CFG` register"]
pub struct ICM_CFG_SPEC;
unsafe impl crate::RegisterSpec for ICM_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
