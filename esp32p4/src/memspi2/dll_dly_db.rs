#[doc = "Register `DLL_DLY_DB` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DLL_DLY_DB` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dll_db_cfg_vld_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn dll_db_cnt_mode_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn dll_db_cnt_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn dll_din_dly_sel(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dll_db_cfg_vld_cnt(&mut self) -> crate::FieldWriter<'_, DLL_DLY_DB_SPEC, 8> {
        <crate::FieldWriter<'_, DLL_DLY_DB_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn dll_db_cnt_mode_sel(&mut self) -> crate::FieldWriter<'_, DLL_DLY_DB_SPEC, 4> {
        <crate::FieldWriter<'_, DLL_DLY_DB_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn dll_db_cnt_clr(&mut self) -> crate::BitWriter<'_, DLL_DLY_DB_SPEC> {
        <crate::BitWriter<'_, DLL_DLY_DB_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn dll_din_dly_sel(&mut self) -> crate::BitWriter<'_, DLL_DLY_DB_SPEC> {
        <crate::BitWriter<'_, DLL_DLY_DB_SPEC>>::new(self, 13)
    }
}
#[doc = "`DLL_DLY_DB` register"]
pub struct DLL_DLY_DB_SPEC;
unsafe impl crate::RegisterSpec for DLL_DLY_DB_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
