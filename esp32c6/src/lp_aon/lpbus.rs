#[doc = "Register `LPBUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPBUS` writer"]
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
    #[doc = "Bits 16:18 - This field controls fast memory WPULSE parameter."]
    #[inline(always)]
    pub fn fast_mem_wpulse(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:21 - This field controls fast memory WA parameter."]
    #[inline(always)]
    pub fn fast_mem_wa(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bits 22:23 - This field controls fast memory RA parameter."]
    #[inline(always)]
    pub fn fast_mem_ra(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn fast_mem_mux_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn fast_mem_mux_sel_status(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn fast_mem_mux_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 16:18 - This field controls fast memory WPULSE parameter."]
    #[inline(always)]
    pub fn fast_mem_wpulse(&mut self) -> crate::FieldWriter<'_, LPBUS_SPEC, 3> {
        <crate::FieldWriter<'_, LPBUS_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bits 19:21 - This field controls fast memory WA parameter."]
    #[inline(always)]
    pub fn fast_mem_wa(&mut self) -> crate::FieldWriter<'_, LPBUS_SPEC, 3> {
        <crate::FieldWriter<'_, LPBUS_SPEC, 3>>::new(self, 19)
    }
    #[doc = "Bits 22:23 - This field controls fast memory RA parameter."]
    #[inline(always)]
    pub fn fast_mem_ra(&mut self) -> crate::FieldWriter<'_, LPBUS_SPEC, 2> {
        <crate::FieldWriter<'_, LPBUS_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn fast_mem_mux_sel_update(&mut self) -> crate::BitWriter<'_, LPBUS_SPEC> {
        <crate::BitWriter<'_, LPBUS_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn fast_mem_mux_sel(&mut self) -> crate::BitWriter<'_, LPBUS_SPEC> {
        <crate::BitWriter<'_, LPBUS_SPEC>>::new(self, 31)
    }
}
#[doc = "`LPBUS` register"]
pub struct LPBUS_SPEC;
unsafe impl crate::RegisterSpec for LPBUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xb020_0000;
}
