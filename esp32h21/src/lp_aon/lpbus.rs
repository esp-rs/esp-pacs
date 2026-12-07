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
    #[doc = "Bits 16:18 - This field controls fast memory WPULSE parameter. 0b000 for 1.1V/1.0V/0.9V operating Voltage."]
    #[inline(always)]
    pub fn fast_mem_wpulse(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:21 - This field controls fast memory WA parameter. 0b100 for 1.1V operating Voltage, 0b101 for 1.0V, 0b110 for 0.9V."]
    #[inline(always)]
    pub fn fast_mem_wa(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bits 22:23 - This field controls fast memory RA parameter. 0b00 for 1.1V/1.0V operating Voltage, 0b01 for 0.9V."]
    #[inline(always)]
    pub fn fast_mem_ra(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:27 - This field controls fast memory RM parameter. 0b0011 for 1.1V operating Voltage, 0b0010 for 1.0V, 0b0000 for 0.9V."]
    #[inline(always)]
    pub fn fast_mem_rm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bit 28 - reserved"]
    #[inline(always)]
    pub fn fast_mem_mux_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - reserved"]
    #[inline(always)]
    pub fn fast_mem_mux_sel_status(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - reserved"]
    #[inline(always)]
    pub fn fast_mem_mux_sel_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - reserved"]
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
    #[doc = "Bits 16:18 - This field controls fast memory WPULSE parameter. 0b000 for 1.1V/1.0V/0.9V operating Voltage."]
    #[inline(always)]
    pub fn fast_mem_wpulse(&mut self) -> crate::FieldWriter<'_, LPBUS_SPEC, 3> {
        <crate::FieldWriter<'_, LPBUS_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bits 19:21 - This field controls fast memory WA parameter. 0b100 for 1.1V operating Voltage, 0b101 for 1.0V, 0b110 for 0.9V."]
    #[inline(always)]
    pub fn fast_mem_wa(&mut self) -> crate::FieldWriter<'_, LPBUS_SPEC, 3> {
        <crate::FieldWriter<'_, LPBUS_SPEC, 3>>::new(self, 19)
    }
    #[doc = "Bits 22:23 - This field controls fast memory RA parameter. 0b00 for 1.1V/1.0V operating Voltage, 0b01 for 0.9V."]
    #[inline(always)]
    pub fn fast_mem_ra(&mut self) -> crate::FieldWriter<'_, LPBUS_SPEC, 2> {
        <crate::FieldWriter<'_, LPBUS_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 24:27 - This field controls fast memory RM parameter. 0b0011 for 1.1V operating Voltage, 0b0010 for 1.0V, 0b0000 for 0.9V."]
    #[inline(always)]
    pub fn fast_mem_rm(&mut self) -> crate::FieldWriter<'_, LPBUS_SPEC, 4> {
        <crate::FieldWriter<'_, LPBUS_SPEC, 4>>::new(self, 24)
    }
}
#[doc = "`LPBUS` register"]
pub struct LPBUS_SPEC;
unsafe impl crate::RegisterSpec for LPBUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0228_0000;
}
