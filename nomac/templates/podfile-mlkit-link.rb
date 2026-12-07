    # nomac:mlkit-link begin
    # x86Sim xcbuild resource copy fails on read-only files (ML Kit ships its resources as 0555).
    system('chmod', '-R', 'u+w', installer.sandbox.root.to_s)
    # ld64.lld crashes on the ML Kit objects (no MH_SUBSECTIONS_VIA_SYMBOLS): skip relative ObjC method lists.
    installer.aggregate_targets.each do |at|
      at.user_project.native_targets.each do |t|
        t.build_configurations.each do |c|
          f = c.build_settings['OTHER_LDFLAGS'] || ['$(inherited)']
          f = f.split if f.is_a?(String)
          f << '-Wl,-no_objc_relative_method_lists' unless f.include?('-Wl,-no_objc_relative_method_lists')
          c.build_settings['OTHER_LDFLAGS'] = f
        end
      end
      at.user_project.save
    end
    # nomac:mlkit-link end
