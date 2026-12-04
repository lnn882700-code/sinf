// Take a look at the license at the top of the repository in the LICENSE file.

use super::*;
use std::ffi::{CStr, c_char, c_void};
use std::mem::{MaybeUninit, transmute};
use std::ptr::{null, null_mut};

type VkFlags = u32;
type VkResult = i32;
type VkDeviceSize = u64;
type VkSampleCountFlags = VkFlags;

const VK_SUCCESS: VkResult = 0;
const VK_MAX_PHYSICAL_DEVICE_NAME_SIZE: usize = 256;
const VK_UUID_SIZE: usize = 16;
const VK_MAX_MEMORY_HEAPS: usize = 16;
const VK_MAX_MEMORY_TYPES: usize = 32;

const VK_MEMORY_HEAP_DEVICE_LOCAL_BIT: u32 = 0x00000001;

const VK_STRUCTURE_TYPE_APPLICATION_INFO: u32 = 0;

const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2: i32 = 1000059001;
const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PROPERTIES_2: i32 = 1000059006;
const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PCI_BUS_INFO_PROPERTIES_EXT: i32 = 1000212000;
const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_BUDGET_PROPERTIES_EXT: i32 = 1000237000;

const VK_KHR_GET_PHYSICAL_DEVICE_PROPERTIES_2_EXTENSION_NAME: &CStr =
    c"VK_KHR_get_physical_device_properties2";
const VK_EXT_MEMORY_BUDGET_EXTENSION_NAME: &CStr = c"VK_EXT_memory_budget";

type VkInstance = *mut c_void;
type VkPhysicalDevice = *mut c_void;

#[repr(C)]
struct VkApplicationInfo {
    s_type: u32,
    p_next: *const c_void,
    p_application_name: *const c_char,
    application_version: u32,
    p_engine_name: *const c_char,
    engine_version: u32,
    api_version: u32,
}

#[repr(C)]
struct VkInstanceCreateInfo {
    s_type: u32,
    p_next: *const c_void,
    flags: VkFlags,
    p_application_info: *const VkApplicationInfo,
    enabled_layer_count: u32,
    pp_enabled_layer_names: *const *const c_char,
    enabled_extension_count: u32,
    pp_enabled_extension_names: *const *const c_char,
}

#[repr(C)]
#[allow(non_snake_case)]
struct VkPhysicalDeviceLimits {
    maxImageDimension1D: u32,
    maxImageDimension2D: u32,
    maxImageDimension3D: u32,
    maxImageDimensionCube: u32,
    maxImageArrayLayers: u32,
    maxTexelBufferElements: u32,
    maxUniformBufferRange: u32,
    maxStorageBufferRange: u32,
    maxPushConstantsSize: u32,
    maxMemoryAllocationCount: u32,
    maxSamplerAllocationCount: u32,
    bufferImageGranularity: VkDeviceSize,
    sparseAddressSpaceSize: VkDeviceSize,
    maxBoundDescriptorSets: u32,
    maxPerStageDescriptorSamplers: u32,
    maxPerStageDescriptorUniformBuffers: u32,
    maxPerStageDescriptorStorageBuffers: u32,
    maxPerStageDescriptorSampledImages: u32,
    maxPerStageDescriptorStorageImages: u32,
    maxPerStageDescriptorInputAttachments: u32,
    maxPerStageResources: u32,
    maxDescriptorSetSamplers: u32,
    maxDescriptorSetUniformBuffers: u32,
    maxDescriptorSetUniformBuffersDynamic: u32,
    maxDescriptorSetStorageBuffers: u32,
    maxDescriptorSetStorageBuffersDynamic: u32,
    maxDescriptorSetSampledImages: u32,
    maxDescriptorSetStorageImages: u32,
    maxDescriptorSetInputAttachments: u32,
    maxVertexInputAttributes: u32,
    maxVertexInputBindings: u32,
    maxVertexInputAttributeOffset: u32,
    maxVertexInputBindingStride: u32,
    maxVertexOutputComponents: u32,
    maxTessellationGenerationLevel: u32,
    maxTessellationPatchSize: u32,
    maxTessellationControlPerVertexInputComponents: u32,
    maxTessellationControlPerVertexOutputComponents: u32,
    maxTessellationControlPerPatchOutputComponents: u32,
    maxTessellationControlTotalOutputComponents: u32,
    maxTessellationEvaluationInputComponents: u32,
    maxTessellationEvaluationOutputComponents: u32,
    maxGeometryShaderInvocations: u32,
    maxGeometryInputComponents: u32,
    maxGeometryOutputComponents: u32,
    maxGeometryOutputVertices: u32,
    maxGeometryTotalOutputComponents: u32,
    maxFragmentInputComponents: u32,
    maxFragmentOutputAttachments: u32,
    maxFragmentDualSrcAttachments: u32,
    maxFragmentCombinedOutputResources: u32,
    maxComputeSharedMemorySize: u32,
    maxComputeWorkGroupCount: [u32; 3],
    maxComputeWorkGroupInvocations: u32,
    maxComputeWorkGroupSize: [u32; 3],
    subPixelPrecisionBits: u32,
    subTexelPrecisionBits: u32,
    mipmapPrecisionBits: u32,
    maxDrawIndexedIndexValue: u32,
    maxDrawIndirectCount: u32,
    maxSamplerLodBias: f32,
    maxSamplerAnisotropy: f32,
    maxViewports: u32,
    maxViewportDimensions: [u32; 2],
    viewportBoundsRange: [f32; 2],
    viewportSubPixelBits: u32,
    minMemoryMapAlignment: usize,
    minTexelBufferOffsetAlignment: VkDeviceSize,
    minUniformBufferOffsetAlignment: VkDeviceSize,
    minStorageBufferOffsetAlignment: VkDeviceSize,
    minTexelOffset: i32,
    maxTexelOffset: u32,
    minTexelGatherOffset: i32,
    maxTexelGatherOffset: u32,
    minInterpolationOffset: f32,
    maxInterpolationOffset: f32,
    subPixelInterpolationOffsetBits: u32,
    maxFramebufferWidth: u32,
    maxFramebufferHeight: u32,
    maxFramebufferLayers: u32,
    framebufferColorSampleCounts: VkSampleCountFlags,
    framebufferDepthSampleCounts: VkSampleCountFlags,
    framebufferStencilSampleCounts: VkSampleCountFlags,
    framebufferNoAttachmentsSampleCounts: VkSampleCountFlags,
    maxColorAttachments: u32,
    sampledImageColorSampleCounts: VkSampleCountFlags,
    sampledImageIntegerSampleCounts: VkSampleCountFlags,
    sampledImageDepthSampleCounts: VkSampleCountFlags,
    sampledImageStencilSampleCounts: VkSampleCountFlags,
    storageImageSampleCounts: VkSampleCountFlags,
    maxSampleMaskWords: u32,
    timestampComputeAndGraphics: u32,
    timestampPeriod: f32,
    maxClipDistances: u32,
    maxCullDistances: u32,
    maxCombinedClipAndCullDistances: u32,
    discreteQueuePriorities: u32,
    pointSizeRange: [f32; 2],
    lineWidthRange: [f32; 2],
    pointSizeGranularity: f32,
    lineWidthGranularity: f32,
    strictLines: u32,
    standardSampleLocations: u32,
    optimalBufferCopyOffsetAlignment: VkDeviceSize,
    optimalBufferCopyRowPitchAlignment: VkDeviceSize,
    nonCoherentAtomSize: VkDeviceSize,
}

#[repr(C)]
#[allow(non_snake_case)]
struct VkPhysicalDeviceSparseProperties {
    residency_standard_2D_block_shape: u32,
    residency_standard_2D_multisample_block_shape: u32,
    residency_standard_3D_block_shape: u32,
    residency_aligned_mip_size: u32,
    residency_non_resident_strict: u32,
}

#[repr(C)]
struct VkPhysicalDeviceProperties {
    api_version: u32,
    driver_version: u32,
    vendor_id: u32,
    device_id: u32,
    device_type: u32,
    device_name: [c_char; VK_MAX_PHYSICAL_DEVICE_NAME_SIZE],
    pipeline_cache_uuid: [u8; VK_UUID_SIZE],
    limits: VkPhysicalDeviceLimits,
    sparse_properties: VkPhysicalDeviceSparseProperties,
}

#[repr(C)]
struct VkPhysicalDeviceProperties2 {
    s_type: i32,
    p_next: *mut c_void,
    properties: VkPhysicalDeviceProperties,
}

#[repr(C)]
struct VkPhysicalDevicePCIBusInfoPropertiesEXT {
    s_type: i32,
    p_next: *mut c_void,
    pci_domain: u32,
    pci_bus: u32,
    pci_device: u32,
    pci_function: u32,
}

#[repr(C)]
struct VkMemoryHeap {
    size: VkDeviceSize,
    flags: VkFlags,
}

#[repr(C)]
struct VkMemoryType {
    property_flags: VkFlags,
    heap_index: u32,
}

#[repr(C)]
struct VkPhysicalDeviceMemoryProperties {
    memory_type_count: u32,
    memory_types: [VkMemoryType; VK_MAX_MEMORY_TYPES],
    memory_heap_count: u32,
    memory_heaps: [VkMemoryHeap; VK_MAX_MEMORY_HEAPS],
}

#[repr(C)]
struct VkPhysicalDeviceMemoryBudgetPropertiesEXT {
    s_type: i32,
    p_next: *mut c_void,
    heap_budget: [VkDeviceSize; VK_MAX_MEMORY_HEAPS],
    heap_usage: [VkDeviceSize; VK_MAX_MEMORY_HEAPS],
}

#[repr(C)]
struct VkPhysicalDeviceMemoryProperties2 {
    s_type: i32,
    p_next: *mut c_void,
    memory_properties: VkPhysicalDeviceMemoryProperties,
}

type PfnVkCreateInstance = unsafe extern "system" fn(
    *const VkInstanceCreateInfo,
    *const c_void,
    *mut VkInstance,
) -> VkResult;
type PfnVkDestroyInstance = unsafe extern "system" fn(VkInstance, *const c_void);
type PfnVkEnumeratePhysicalDevices =
    unsafe extern "system" fn(VkInstance, *mut u32, *mut VkPhysicalDevice) -> VkResult;
type PfnVkGetPhysicalDeviceMemoryProperties =
    unsafe extern "system" fn(VkPhysicalDevice, *mut VkPhysicalDeviceMemoryProperties);
type PfnVkGetInstanceProcAddr = unsafe extern "system" fn(VkInstance, *const c_char) -> *mut c_void;

// Extension to query PCI.
type PfnVkGetPhysicalDeviceProperties2KHR =
    unsafe extern "system" fn(VkPhysicalDevice, *mut VkPhysicalDeviceProperties2);
// Extension to query used VRAM.
type PfnVkGetPhysicalDeviceMemoryProperties2KHR =
    unsafe extern "system" fn(VkPhysicalDevice, *mut VkPhysicalDeviceMemoryProperties2);

unsafe fn try_create_instance(
    create_instance: PfnVkCreateInstance,
    extensions: &[*const c_char],
    app_info: &VkApplicationInfo,
) -> Option<VkInstance> {
    let mut instance: VkInstance = null_mut();
    let create_info = VkInstanceCreateInfo {
        s_type: 1,
        p_next: null(),
        flags: 0,
        p_application_info: app_info,
        enabled_layer_count: 0,
        pp_enabled_layer_names: null(),
        enabled_extension_count: extensions.len() as _,
        pp_enabled_extension_names: extensions.as_ptr(),
    };
    unsafe {
        let res = create_instance(&create_info, null(), &mut instance);
        if res != VK_SUCCESS {
            sinf_debug!("vkCreateInstance failed: {res}");
            None
        } else {
            Some(instance)
        }
    }
}

pub(crate) struct Vulkan {
    lib_handle: *mut c_void,
    instance: VkInstance,
    destroy_instance: PfnVkDestroyInstance,
    enumerate_physical_devices: PfnVkEnumeratePhysicalDevices,
    get_physical_device_memory_properties: PfnVkGetPhysicalDeviceMemoryProperties,
    get_physical_device_properties_2_khr: PfnVkGetPhysicalDeviceProperties2KHR,
    get_physical_device_memory_properties_2: Option<PfnVkGetPhysicalDeviceMemoryProperties2KHR>,
}

impl Vulkan {
    pub(crate) fn load() -> Option<Self> {
        unsafe {
            let lib_name = c"libvulkan.so.1";
            let lib_handle = libc::dlopen(lib_name.as_ptr(), libc::RTLD_NOW);
            if lib_handle.is_null() {
                sinf_debug!("Failed to load {lib_name:?}");
                return None;
            }

            match Self::load_symbols(lib_handle) {
                Some(ret) => Some(ret),
                None => {
                    libc::dlclose(lib_handle);
                    None
                }
            }
        }
    }

    unsafe fn load_symbols(lib_handle: *mut c_void) -> Option<Self> {
        unsafe {
            let create_instance = load_sym!(lib_handle, c"vkCreateInstance", PfnVkCreateInstance)?;
            let destroy_instance =
                load_sym!(lib_handle, c"vkDestroyInstance", PfnVkDestroyInstance)?;
            let enumerate_physical_devices = load_sym!(
                lib_handle,
                c"vkEnumeratePhysicalDevices",
                PfnVkEnumeratePhysicalDevices,
            )?;
            let get_physical_device_memory_properties = load_sym!(
                lib_handle,
                c"vkGetPhysicalDeviceMemoryProperties",
                PfnVkGetPhysicalDeviceMemoryProperties,
            )?;
            let get_instance_proc_addr = load_sym!(
                lib_handle,
                c"vkGetInstanceProcAddr",
                PfnVkGetInstanceProcAddr
            )?;

            let app_info = VkApplicationInfo {
                s_type: VK_STRUCTURE_TYPE_APPLICATION_INFO,
                p_next: null(),
                p_application_name: null(),
                application_version: 0,
                p_engine_name: null(),
                engine_version: 0,
                api_version: (1 << 22) | (1 << 12), // Vulkan 1.1.
            };

            // This extension must be enabled to query the `PCI` and "used memory"
            // information.
            let mut extensions = vec![
                VK_KHR_GET_PHYSICAL_DEVICE_PROPERTIES_2_EXTENSION_NAME.as_ptr(),
                VK_EXT_MEMORY_BUDGET_EXTENSION_NAME.as_ptr(),
            ];

            let instance =
                try_create_instance(create_instance, &extensions, &app_info).or_else(|| {
                    // Retry without the "used memory" extension.
                    extensions.pop();
                    try_create_instance(create_instance, &extensions, &app_info)
                })?;

            // Try to get the extension function address.
            let ext_fn_name = c"vkGetPhysicalDeviceProperties2KHR";
            let get_physical_device_properties_2_khr_ptr =
                get_instance_proc_addr(instance, ext_fn_name.as_ptr());

            if get_physical_device_properties_2_khr_ptr.is_null() {
                sinf_debug!("Extension function {ext_fn_name:?} not available");
                destroy_instance(instance, null());
                return None;
            }

            let ext_fn_name = c"vkGetPhysicalDeviceMemoryProperties2KHR";
            let get_physical_device_memory_properties_2 =
                get_instance_proc_addr(instance, ext_fn_name.as_ptr());
            let get_physical_device_memory_properties_2 = if get_physical_device_memory_properties_2
                .is_null()
            {
                None
            } else {
                Some(transmute::<
                    *mut c_void,
                    PfnVkGetPhysicalDeviceMemoryProperties2KHR,
                >(get_physical_device_memory_properties_2))
            };

            Some(Self {
                lib_handle,
                instance,
                destroy_instance,
                enumerate_physical_devices,
                get_physical_device_memory_properties,
                get_physical_device_properties_2_khr: transmute::<
                    *mut c_void,
                    PfnVkGetPhysicalDeviceProperties2KHR,
                >(
                    get_physical_device_properties_2_khr_ptr
                ),
                get_physical_device_memory_properties_2,
            })
        }
    }

    pub(crate) fn get_vulkan_info(&self, gpus: &mut [Gpu]) {
        unsafe {
            let mut device_count: u32 = 0;
            (self.enumerate_physical_devices)(self.instance, &mut device_count, null_mut());

            if device_count == 0 {
                return;
            }
            let mut devices = vec![null_mut(); device_count as usize];
            (self.enumerate_physical_devices)(
                self.instance,
                &mut device_count,
                devices.as_mut_ptr(),
            );

            for device in devices {
                let mut pci_properties = VkPhysicalDevicePCIBusInfoPropertiesEXT {
                    s_type: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PCI_BUS_INFO_PROPERTIES_EXT,
                    p_next: null_mut(),
                    pci_domain: 0,
                    pci_bus: 0,
                    pci_device: 0,
                    pci_function: 0,
                };

                let mut props2 = VkPhysicalDeviceProperties2 {
                    s_type: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2,
                    p_next: &mut pci_properties as *mut _ as *mut c_void,
                    properties: std::mem::zeroed(),
                };

                (self.get_physical_device_properties_2_khr)(device, &mut props2);

                // Format the extracted PCI string explicitly to match the `NVML`/`sys/drm`
                // format.
                let pci = PCI {
                    domain: pci_properties.pci_domain,
                    bus: pci_properties.pci_bus,
                    device: pci_properties.pci_device,
                    function: pci_properties.pci_function,
                };

                // Discover no new GPUs here; only add extra information to existing ones.
                let Some(gpu) = gpus
                    .iter_mut()
                    .find(|gpu| !gpu.inner.updated && gpu.inner.pci == pci)
                else {
                    continue;
                };

                if gpu.inner.model.is_none() {
                    gpu.inner.model = convert_to_string(&props2.properties.device_name);
                }

                if let Some(get_physical_device_memory_properties_2) =
                    self.get_physical_device_memory_properties_2
                {
                    let mut budget_properties = VkPhysicalDeviceMemoryBudgetPropertiesEXT {
                        s_type: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_BUDGET_PROPERTIES_EXT,
                        p_next: null_mut(),
                        heap_budget: [0; VK_MAX_MEMORY_HEAPS],
                        heap_usage: [0; VK_MAX_MEMORY_HEAPS],
                    };
                    let mut mem_props2 = VkPhysicalDeviceMemoryProperties2 {
                        s_type: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PROPERTIES_2,
                        p_next: &mut budget_properties as *mut _ as *mut c_void,
                        memory_properties: std::mem::zeroed(),
                    };
                    get_physical_device_memory_properties_2(device, &mut mem_props2);

                    let heap_count = mem_props2.memory_properties.memory_heap_count as usize;

                    let mut total_memory: u64 = 0;
                    let mut used_memory: u64 = 0;
                    let mut found_vram = false;
                    for h in 0..heap_count {
                        let heap = &mem_props2.memory_properties.memory_heaps[h];
                        let is_vram = (heap.flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT) != 0;
                        // Embedded GPUs do not always have their own memory and instead use
                        // the system's. For simplicity, all memory that is not VRAM is
                        // deliberately ignored.
                        if !is_vram {
                            continue;
                        }

                        found_vram = true;
                        total_memory = total_memory.saturating_add(heap.size);
                        used_memory = used_memory.saturating_add(budget_properties.heap_usage[h]);
                    }
                    if found_vram {
                        gpu.inner.total_memory = Some(total_memory);
                        gpu.inner.used_memory = Some(used_memory);
                    } else {
                        gpu.inner.total_memory = None;
                        gpu.inner.used_memory = None;
                    }
                } else {
                    // When used memory is not accessible.
                    let mut mem_props = MaybeUninit::<VkPhysicalDeviceMemoryProperties>::uninit();
                    (self.get_physical_device_memory_properties)(device, mem_props.as_mut_ptr());
                    let mem_props = mem_props.assume_init();

                    let mut total_memory: u64 = 0;
                    let mut found_total = false;
                    #[allow(clippy::needless_range_loop)]
                    for h in 0..(mem_props.memory_heap_count as usize) {
                        let heap = &mem_props.memory_heaps[h];
                        let is_vram = (heap.flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT) != 0;
                        // Embedded GPUs do not always have their own memory and instead use
                        // the system's. For simplicity, all memory that is not VRAM is
                        // deliberately ignored.
                        if !is_vram {
                            continue;
                        }
                        found_total = true;
                        total_memory = total_memory.saturating_add(mem_props.memory_heaps[h].size);
                    }
                    if found_total {
                        gpu.inner.total_memory = Some(total_memory);
                    } else {
                        gpu.inner.total_memory = None;
                    }
                }
                gpu.inner.updated = true;
            }
        }
    }
}

impl Drop for Vulkan {
    fn drop(&mut self) {
        unsafe {
            // Clean up the Vulkan instance and the loaded library handle.
            (self.destroy_instance)(self.instance, null());
            libc::dlclose(self.lib_handle);
        }
    }
}
