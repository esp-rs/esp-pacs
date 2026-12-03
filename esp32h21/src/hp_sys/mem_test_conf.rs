#[doc = "Register `MEM_TEST_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_TEST_CONF` writer"]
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
    #[doc = "Bits 0:2 - This field controls hp system memory WPULSE parameter. 0b000 for 1.1V/1.0V/0.9V operating Voltage."]
    #[inline(always)]
    pub fn hp_mem_wpulse(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - This field controls hp system memory WA parameter. 0b100 for 1.1V operating Voltage, 0b101 for 1.0V, 0b110 for 0.9V."]
    #[inline(always)]
    pub fn hp_mem_wa(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:7 - This field controls hp system memory RA parameter. 0b00 for 1.1V/1.0V operating Voltage, 0b01 for 0.9V."]
    #[inline(always)]
    pub fn hp_mem_ra(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:11 - This field controls hp system memory RM parameter. 0b0011 for 1.1V operating Voltage, 0b0010 for 1.0V, 0b0000 for 0.9V."]
    #[inline(always)]
    pub fn hp_mem_rm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - This field controls rom RM parameter. 0b0011 for 1.1V operating Voltage, 0b0010 for 1.0V, 0b0010(default) or 0b0001(slow) for 0.9V."]
    #[inline(always)]
    pub fn rom_rm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - This field controls hp system memory WPULSE parameter. 0b000 for 1.1V/1.0V/0.9V operating Voltage."]
    #[inline(always)]
    pub fn hp_mem_wpulse(&mut self) -> crate::FieldWriter<'_, MEM_TEST_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_TEST_CONF_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - This field controls hp system memory WA parameter. 0b100 for 1.1V operating Voltage, 0b101 for 1.0V, 0b110 for 0.9V."]
    #[inline(always)]
    pub fn hp_mem_wa(&mut self) -> crate::FieldWriter<'_, MEM_TEST_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, MEM_TEST_CONF_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:7 - This field controls hp system memory RA parameter. 0b00 for 1.1V/1.0V operating Voltage, 0b01 for 0.9V."]
    #[inline(always)]
    pub fn hp_mem_ra(&mut self) -> crate::FieldWriter<'_, MEM_TEST_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, MEM_TEST_CONF_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:11 - This field controls hp system memory RM parameter. 0b0011 for 1.1V operating Voltage, 0b0010 for 1.0V, 0b0000 for 0.9V."]
    #[inline(always)]
    pub fn hp_mem_rm(&mut self) -> crate::FieldWriter<'_, MEM_TEST_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, MEM_TEST_CONF_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15 - This field controls rom RM parameter. 0b0011 for 1.1V operating Voltage, 0b0010 for 1.0V, 0b0010(default) or 0b0001(slow) for 0.9V."]
    #[inline(always)]
    pub fn rom_rm(&mut self) -> crate::FieldWriter<'_, MEM_TEST_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, MEM_TEST_CONF_SPEC, 4>>::new(self, 12)
    }
}
#[doc = "`MEM_TEST_CONF` register"]
pub struct MEM_TEST_CONF_SPEC;
unsafe impl crate::RegisterSpec for MEM_TEST_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2228;
}
