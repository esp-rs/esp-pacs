#[doc = "Register `LP_CORE_ERR_RESP_DIS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_CORE_ERR_RESP_DIS` writer"]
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
    #[doc = "Bits 0:2 - Set bit0 to disable ibus err resp;Set bit1 to disable dbus err resp; Set bit 2 to disable ahb err resp."]
    #[inline(always)]
    pub fn lp_core_err_resp_dis(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Set bit0 to disable ibus err resp;Set bit1 to disable dbus err resp; Set bit 2 to disable ahb err resp."]
    #[inline(always)]
    pub fn lp_core_err_resp_dis(&mut self) -> crate::FieldWriter<'_, LP_CORE_ERR_RESP_DIS_SPEC, 3> {
        <crate::FieldWriter<'_, LP_CORE_ERR_RESP_DIS_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`LP_CORE_ERR_RESP_DIS` register"]
pub struct LP_CORE_ERR_RESP_DIS_SPEC;
unsafe impl crate::RegisterSpec for LP_CORE_ERR_RESP_DIS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
