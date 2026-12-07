#[doc = "Register `COMMAND_BUF_PORT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COMMAND_BUF_PORT` writer"]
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
    #[doc = "Bits 0:31 - Contains a Command Descriptor structure that depends on the requested transfer type. Command Descriptor structure is used to schedule the transfers to devices on I3C bus."]
    #[inline(always)]
    pub fn reg_command(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Contains a Command Descriptor structure that depends on the requested transfer type. Command Descriptor structure is used to schedule the transfers to devices on I3C bus."]
    #[inline(always)]
    pub fn reg_command(&mut self) -> crate::FieldWriter<'_, COMMAND_BUF_PORT_SPEC, 32, u32> {
        <crate::FieldWriter<'_, COMMAND_BUF_PORT_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`COMMAND_BUF_PORT` register"]
pub struct COMMAND_BUF_PORT_SPEC;
unsafe impl crate::RegisterSpec for COMMAND_BUF_PORT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
