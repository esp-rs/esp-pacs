#[doc = "Register `FILTER_COMPARATOR_CONTROL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER_COMPARATOR_CONTROL` writer"]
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
    #[doc = "Bit 0 - Determines which input to compare against the primary comparator, \\\\0: iaddr, \\\\1: tval."]
    #[inline(always)]
    pub fn p_input(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 2:4 - Select the primary comparator function. \\\\0: equal, \\\\1: not equal, \\\\2: less than, \\\\3: less than or equal, \\\\4: greater than, \\\\5: greater than or equal, \\\\other: always match"]
    #[inline(always)]
    pub fn p_function(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bit 5 - Generate a trace packet explicitly reporting the address that cause the primary match"]
    #[inline(always)]
    pub fn p_notify(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 8 - Determines which input to compare against the secondary comparator, \\\\0: iaddr, \\\\1: tval."]
    #[inline(always)]
    pub fn s_input(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 10:12 - Select the secondary comparator function. \\\\0: equal, \\\\1: not equal, \\\\2: less than, \\\\3: less than or equal, \\\\4: greater than, \\\\5: greater than or equal, \\\\other: always match"]
    #[inline(always)]
    pub fn s_function(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 7) as u8)
    }
    #[doc = "Bit 13 - Generate a trace packet explicitly reporting the address that cause the secondary match"]
    #[inline(always)]
    pub fn s_notify(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 16:17 - 0: only primary matches, \\\\1: primary and secondary comparator both matches(P\\&\\&S),\\\\ 2:either primary or secondary comparator matches !(P\\&\\&S), \\\\3: set when primary matches and continue to match until after secondary comparator matches"]
    #[inline(always)]
    pub fn match_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Determines which input to compare against the primary comparator, \\\\0: iaddr, \\\\1: tval."]
    #[inline(always)]
    pub fn p_input(&mut self) -> crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 2:4 - Select the primary comparator function. \\\\0: equal, \\\\1: not equal, \\\\2: less than, \\\\3: less than or equal, \\\\4: greater than, \\\\5: greater than or equal, \\\\other: always match"]
    #[inline(always)]
    pub fn p_function(&mut self) -> crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 3> {
        <crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 3>>::new(self, 2)
    }
    #[doc = "Bit 5 - Generate a trace packet explicitly reporting the address that cause the primary match"]
    #[inline(always)]
    pub fn p_notify(&mut self) -> crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 8 - Determines which input to compare against the secondary comparator, \\\\0: iaddr, \\\\1: tval."]
    #[inline(always)]
    pub fn s_input(&mut self) -> crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 10:12 - Select the secondary comparator function. \\\\0: equal, \\\\1: not equal, \\\\2: less than, \\\\3: less than or equal, \\\\4: greater than, \\\\5: greater than or equal, \\\\other: always match"]
    #[inline(always)]
    pub fn s_function(&mut self) -> crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 3> {
        <crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 3>>::new(self, 10)
    }
    #[doc = "Bit 13 - Generate a trace packet explicitly reporting the address that cause the secondary match"]
    #[inline(always)]
    pub fn s_notify(&mut self) -> crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 16:17 - 0: only primary matches, \\\\1: primary and secondary comparator both matches(P\\&\\&S),\\\\ 2:either primary or secondary comparator matches !(P\\&\\&S), \\\\3: set when primary matches and continue to match until after secondary comparator matches"]
    #[inline(always)]
    pub fn match_mode(&mut self) -> crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 2> {
        <crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 2>>::new(self, 16)
    }
}
#[doc = "`FILTER_COMPARATOR_CONTROL` register"]
pub struct FILTER_COMPARATOR_CONTROL_SPEC;
unsafe impl crate::RegisterSpec for FILTER_COMPARATOR_CONTROL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
